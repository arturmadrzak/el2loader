#![no_main]
#![no_std]

use uefi::prelude::*;

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();

    log::info!("Hello from payload!");

    Status::SUCCESS
}
