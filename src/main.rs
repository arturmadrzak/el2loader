#![no_main]
#![no_std]

use core::time::Duration;
use uefi::prelude::*;

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();

    log::info!("EL2 loader started");

    boot::stall(Duration::from_secs(5));

    Status::SUCCESS
}
