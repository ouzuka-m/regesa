//! ACPI (Advanced Configuration and Power Interface) subsystem.
//!
//! Handles table parsing via RSDP, interrupt model identification,
//! legacy 8259 PIC disabling, and Local/IO APIC initialization.

pub mod handler;
pub mod platform;
