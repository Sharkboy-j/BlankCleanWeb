use super::{Host, task};

include!(concat!(env!("OUT_DIR"), "/gate.rs"));

// Network restrictions apply server-wide. Each tab has its own robot selection and credentials.
fn clear_cloud(state: &State) -> Result<()> {
    *lock(&state.auth)? = None;
    *lock(&state.vendor)? = None;
    let mut current = lock(&state.robot)?;
    if let Some(robot) = current.as_mut() {
        robot.map_enabled = false;
        robot.route = Default::default();
    }
    for (robot, _) in lock(&state.others)?.values_mut() {
        robot.map_enabled = false;
        robot.route = Default::default();
    }
    *lock(&state.map)? = None;
    Ok(())
}

pub async fn disable_cloud(host: Host) -> Result<()> {
    task(move || clear_cloud(&host)).await
}

pub async fn cloud_privacy(host: Host, blocked: Option<bool>) -> Result<Value> {
    task(move || {
        if let Some(on) = blocked {
            lock(&host.gate)?.set(on)?;
            if on {
                clear_cloud(&host)?;
            }
        }
        Ok(lock(&host.gate)?.summary())
    })
    .await
}
