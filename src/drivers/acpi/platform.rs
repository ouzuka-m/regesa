use acpi::{AcpiTables, platform::AcpiPlatform};
use spin::lazylock::LazyLock;

use crate::{
    boot::info::RSDP,
    debug,
    drivers::acpi::handler::AcpiHandler,
    memory::address::{PhysExt, VirtExt},
};

pub static ACPI_PLATFORM: LazyLock<AcpiPlatform<AcpiHandler>> = LazyLock::new(|| {
    let rsdp_address = RSDP.to_phys();
    debug!("RSDP table address: {:#x}", rsdp_address.as_u64());

    let tables = unsafe {
        AcpiTables::from_rsdp(AcpiHandler, rsdp_address.as_usize())
            .expect("Failed to get ACPI tables from RSDP")
    };
    debug!("ACPI tables parsed successfully from RSDP");

    AcpiPlatform::new(tables, AcpiHandler).expect("Failed to initialize ACPI platform")
});
