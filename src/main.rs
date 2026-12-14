mod api;
mod keychain;
mod lan {
    include!(concat!(env!("OUT_DIR"), "/lan.rs"));
}
#[path = "../../desktop/src/miot.rs"]
mod miot;
#[path = "../../desktop/src/deerma/events.rs"]
mod deerma_events;
mod password;
mod privacy;
#[path = "../../desktop/src/profiles.rs"]
mod profiles;
mod server;
mod vendor {
    include!(concat!(env!("OUT_DIR"), "/vendor.rs"));
}

use miot::Robot;
use std::sync::Arc;

type Host = Arc<State>;
include!(concat!(env!("OUT_DIR"), "/controller.rs"));

#[tokio::main]
async fn main() -> std::io::Result<()> {
    server::serve().await
}
