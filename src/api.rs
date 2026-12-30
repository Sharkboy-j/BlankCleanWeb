use crate::*;
use serde::de::DeserializeOwned;

fn arg<T: DeserializeOwned>(args: &Value, name: &str) -> Result<T> {
    serde_json::from_value(args[name].clone()).map_err(|_| format!("Некорректный параметр {name}"))
}

pub(super) fn connect_at(
    state: &State,
    saved: &mut Saved,
    address: &str,
    slot: Option<&str>,
) -> Result<(Robot, Value)> {
    let did = saved.did.ok_or(EXPIRED)?;
    if slot != Some(hex::encode(did).as_str()) {
        return Err(EXPIRED.into());
    }
    if saved.mode == xiaomi::Mode::Cloud {
        return Err("reconnect.cloud".into());
    }
    let (mut robot, mut status) = Robot::connect(address, &saved.key, Some(did))?;
    if robot.did != did || saved.model.as_ref() != Some(&robot.model) {
        return Err("По этому адресу другая модель робота.".into());
    }
    robot.route.mode = if lock(&state.gate)?.blocked {
        xiaomi::Mode::Local
    } else {
        saved.mode
    };
    saved.ip = robot.ip.to_string();
    status["cloud"] = json!(false);
    Ok((robot, status))
}

pub async fn dispatch(host: Host, name: &str, args: Value) -> Result<Value> {
    let unit = || arg::<String>(&args, "unit");
    let op = || arg::<String>(&args, "op");
    match name {
        "discover" => return Ok(json!(discover(host).await?)),
        "cloud_privacy" => return privacy::cloud_privacy(host, arg(&args, "blocked")?).await,
        "xiaomi_mode" => return xiaomi::xiaomi_mode(host, unit()?, arg(&args, "mode")?).await,
        "pair" => {
            return pair(
                host,
                arg(&args, "method")?,
                arg(&args, "ip")?,
                arg(&args, "token")?,
                arg(&args, "index")?,
                arg(&args, "save")?,
                arg(&args, "slot")?,
                arg(&args, "mode")?,
            )
            .await;
        }
        "background" => return background(host, unit()?, arg(&args, "slot")?).await,
        "map_access" => map_access(host, unit()?, arg(&args, "enabled")?).await?,
        "fetch_map" => return fetch_map(host, unit()?).await,
        "plan_report" => return plan_report(host, unit()?).await,
        "diagnose" => return diagnose(host, unit()?).await,
        "clean_zone" => {
            clean_zone(
                host,
                unit()?,
                arg(&args, "stamp")?,
                arg(&args, "area")?,
                arg(&args, "additional")?,
            )
            .await?
        }
        "device" => {
            return device(
                host,
                unit()?,
                op()?,
                arg(&args, "value")?,
                arg(&args, "rooms")?,
                arg(&args, "stamp")?,
            )
            .await;
        }
        "deerma_cloud" => return deerma_cloud(host, unit()?, op()?, arg(&args, "key")?).await,
        "deerma_tool" => {
            return deerma_tool(
                host,
                unit()?,
                op()?,
                args["args"].clone(),
                arg(&args, "stamp")?,
            )
            .await;
        }
        "roborock_tool" => return roborock_tool(host, unit()?, op()?, args["args"].clone()).await,
        _ => {
            let name = name.to_owned();
            return task(move || {
                match name.as_str() {
                    "qr_begin" => qr_begin(arg(&args, "region")?, &host)?,
                    "qr_read" => return qr_read(&host),
                    "cancel" => cancel(&host)?,
                    "forget" => forget(&host, arg(&args, "slot")?)?,
                    "dreame_begin" | "mova_begin" | "trouver_begin" => {
                        let begin = match name.as_str() {
                            "mova_begin" => vendor::mova_begin,
                            "trouver_begin" => vendor::trouver_begin,
                            _ => vendor::dreame_begin,
                        };
                        begin(
                            &host,
                            arg(&args, "account")?,
                            arg(&args, "password")?,
                            arg(&args, "region")?,
                        )?
                    }
                    "partner_begin" => vendor::partner_begin(
                        &host,
                        arg(&args, "service")?,
                        arg(&args, "account")?,
                        arg(&args, "password")?,
                        arg(&args, "region")?,
                    )?,
                    "partner_verify" => vendor::partner_verify(
                        &host,
                        arg(&args, "service")?,
                        arg(&args, "code")?,
                    )?,
                    "roborock_begin" => vendor::roborock_begin(&host, arg(&args, "account")?)?,
                    "roborock_verify" => vendor::roborock_verify(&host, arg(&args, "code")?)?,
                    _ => return Err("Неизвестная команда.".into()),
                }
                Ok(Value::Null)
            })
            .await;
        }
    }
    Ok(Value::Null)
}
