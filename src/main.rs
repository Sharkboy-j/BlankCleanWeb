mod api;
mod keychain;
mod lan {
    include!(concat!(env!("OUT_DIR"), "/lan.rs"));
}
mod miot {
    include!(concat!(env!("BC_DESKTOP_SRC"), "/miot.rs"));
}
mod deerma_events {
    include!(concat!(env!("BC_DESKTOP_SRC"), "/deerma/events.rs"));
}
mod password;
mod privacy;
mod profiles {
    include!(concat!(env!("BC_DESKTOP_SRC"), "/profiles.rs"));
}
mod server;
mod vendor {
    include!(concat!(env!("OUT_DIR"), "/vendor.rs"));
}
mod xiaomi {
    use crate::Host;
    include!(concat!(env!("OUT_DIR"), "/xiaomi.rs"));
}

use miot::Robot;
use std::sync::Arc;

type Host = Arc<State>;
include!(concat!(env!("OUT_DIR"), "/controller.rs"));

#[tokio::main]
async fn main() -> std::io::Result<()> {
    server::serve().await
}
