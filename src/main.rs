#![no_main]
#![no_std]

extern crate alloc;

use alloc::vec::Vec;
use uefi::prelude::*;
use uefi::{cstr16, CStr16, Handle};
use uefi::proto::loaded_image::LoadedImage;
use uefi::boot::LoadImageSource;
use uefi::proto::BootPolicy;
use uefi::proto::device_path::{build, DevicePath};

fn boot_device() -> Handle {
    let image = boot::open_protocol_exclusive::<LoadedImage>(
        boot::image_handle(),
    ).unwrap();

    image.device().unwrap()
}

fn load_and_start(device: Handle, path: &CStr16) -> uefi::Result {
    log::info!("Loading {}", path);

    let image = {
        let device_path = boot::open_protocol_exclusive::<DevicePath>(device)?;
        
        let mut buffer = Vec::new();
        
        let mut builder =
            build::DevicePathBuilder::with_vec(&mut buffer);

        for node in device_path.node_iter() {
            builder = builder.push(&node).unwrap();
        }

        let full_path = builder
            .push(&build::media::FilePath {
                path_name: path,
            })
            .unwrap()
            .finalize()
            .unwrap();

        boot::load_image(
            boot::image_handle(),
            LoadImageSource::FromDevicePath {
                device_path: full_path,
                boot_policy: BootPolicy::ExactMatch,
            },
        )?
    };

    boot::start_image(image)?;

    Ok(())
}

fn run() -> uefi::Result {
    let device = boot_device();

    load_and_start(device ,cstr16!("\\qebspilaa64.efi"))?;
    load_and_start(device ,cstr16!("\\EFI\\el2\\slbounce.efi"))?;
    load_and_start(device ,cstr16!("\\EFI\\ubuntu\\grubaa64.efi"))?;

    Ok(())
}

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();

    log::info!("EL2 loader started");

    match run() {
        Ok(()) => Status::SUCCESS,
        Err(error) => {
            log::error!("Boot failed: {:?}", error);
            error.status()
        }
    }
}
