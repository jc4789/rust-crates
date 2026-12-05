// core.NLIB と c.NLIB の見出しから scripts/rustbind.py で作る（#[link(name = ...)] と constexpr n_schema を含む）。
use crate::prelude::*;

pub const N_QUERY_TYPE: &[u8; 5] = b"type\0";
pub const N_TYPE_PROCESS: &[u8; 8] = b"process\0";
pub const N_PROCESS_QUERY_END: &[u8; 4] = b"end\0";
pub const N_PROCESS_QUERY_USAGE: &[u8; 6] = b"usage\0";
pub const N_PROCESS_QUERY_INFO: &[u8; 5] = b"info\0";
pub const N_PROCESS_QUERY_IMAGES: &[u8; 7] = b"images\0";
pub const N_TYPE_THREAD: &[u8; 7] = b"thread\0";
pub const N_THREAD_QUERY_INFO: &[u8; 5] = b"info\0";
pub const N_THREAD_QUERY_STACK: &[u8; 6] = b"stack\0";
pub const N_THREAD_QUERY_FAULTS: &[u8; 7] = b"faults\0";
pub const N_TYPE_COMPLETION_QUEUE: &[u8; 17] = b"completion_queue\0";
pub const N_TYPE_IO_RING: &[u8; 8] = b"io_ring\0";
pub const N_TYPE_TIMER: &[u8; 6] = b"timer\0";
pub const N_TYPE_EVENT: &[u8; 6] = b"event\0";
pub const N_TYPE_SECTION: &[u8; 8] = b"section\0";
pub const N_SECTION_QUERY_INFO: &[u8; 5] = b"info\0";
pub const N_TYPE_PAGER: &[u8; 6] = b"pager\0";
pub const N_TYPE_SANDBOX: &[u8; 8] = b"sandbox\0";
pub const N_TYPE_JOB: &[u8; 4] = b"job\0";
pub const N_JOB_QUERY_USAGE: &[u8; 6] = b"usage\0";
pub const N_JOB_QUERY_FAULTS: &[u8; 7] = b"faults\0";
pub const N_JOB_QUERY_PROCESSES: &[u8; 10] = b"processes\0";
pub const N_JOB_QUERY_CPUS: &[u8; 5] = b"cpus\0";
pub const N_TYPE_FILE: &[u8; 5] = b"file\0";
pub const N_STORE_QUERY_INFO: &[u8; 5] = b"info\0";
pub const N_STORE_QUERY_PATH: &[u8; 5] = b"path\0";
pub const N_STORE_QUERY_VOLUME: &[u8; 7] = b"volume\0";
pub const N_TYPE_CHANNEL: &[u8; 8] = b"channel\0";
pub const N_SERVICES_SERVICE: &[u8; 9] = b"services\0";
pub const N_ACCOUNTS_SERVICE: &[u8; 9] = b"accounts\0";
pub const N_ACCOUNTS_VERIFY_PORT: &[u8; 16] = b"accounts.verify\0";
pub const N_SESSION_SERVICE: &[u8; 8] = b"session\0";
pub const N_MACHINE_SERVICE: &[u8; 8] = b"machine\0";
pub const N_SERVICES_QUERY: &[u8; 9] = b"services\0";
pub const N_ACCOUNTS_QUERY_ALL: &[u8; 9] = b"accounts\0";
pub const N_ACCOUNTS_QUERY_SELF: &[u8; 5] = b"self\0";
pub const N_TYPE_POWER: &[u8; 6] = b"power\0";
pub const N_POWER_QUERY_STATE: &[u8; 6] = b"state\0";
pub const N_POWER_QUERY_EVENTS: &[u8; 7] = b"events\0";
pub const N_TYPE_DEVICE_LEDGER: &[u8; 14] = b"device_ledger\0";
pub const N_TYPE_DEVICE_INTERFACE: &[u8; 17] = b"device_interface\0";
pub const N_TYPE_DEVICE_CLAIM: &[u8; 13] = b"device_claim\0";
pub const N_TYPE_DEVICE_PEER: &[u8; 12] = b"device_peer\0";
pub const N_BUS_ROOT: &[u8; 5] = b"root\0";
pub const N_DEVICE_LEDGER_QUERY_INTERRUPTS: &[u8; 11] = b"interrupts\0";
pub const N_DEVICE_CLAIM_QUERY_INFO: &[u8; 5] = b"info\0";
pub const N_DEVICE_CLAIM_QUERY_DEPENDENTS: &[u8; 11] = b"dependents\0";
pub const N_ACPI_SELF: u64 = 18446744073709551615;
pub const N_ACPI_PARENT: u64 = 18446744073709551614;
pub const N_ACPI_ARGS_MAX: u32 = 7;
pub const N_BUS_PCI: &[u8; 4] = b"pci\0";
pub const N_PROP_PCI_VENDOR: &[u8; 11] = b"pci.vendor\0";
pub const N_PROP_PCI_DEVICE: &[u8; 11] = b"pci.device\0";
pub const N_PROP_PCI_CLASS: &[u8; 10] = b"pci.class\0";
pub const N_PROP_PCI_REVISION: &[u8; 13] = b"pci.revision\0";
pub const N_PROP_PCI_SUBSYSTEM_VENDOR: &[u8; 21] = b"pci.subsystem-vendor\0";
pub const N_PROP_PCI_SUBSYSTEM: &[u8; 14] = b"pci.subsystem\0";
pub const N_PROP_PCI_ADDRESS: &[u8; 12] = b"pci.address\0";
pub const N_PROP_PCI_VIRTUAL: &[u8; 12] = b"pci.virtual\0";
pub const N_PCI_SELF: u64 = 18446744073709551615;
pub const N_BUS_USB: &[u8; 4] = b"usb\0";
pub const N_BUS_USB_INTERFACE: &[u8; 14] = b"usb-interface\0";
pub const N_PROP_USB_VENDOR: &[u8; 11] = b"usb.vendor\0";
pub const N_PROP_USB_PRODUCT: &[u8; 12] = b"usb.product\0";
pub const N_PROP_USB_RELEASE: &[u8; 12] = b"usb.release\0";
pub const N_PROP_USB_CLASS: &[u8; 10] = b"usb.class\0";
pub const N_PROP_USB_INTERFACE: &[u8; 14] = b"usb.interface\0";
pub const N_PROP_USB_SPEED: &[u8; 10] = b"usb.speed\0";
pub const N_BUS_HID: &[u8; 4] = b"hid\0";
pub const N_PROP_HID_VENDOR: &[u8; 11] = b"hid.vendor\0";
pub const N_PROP_HID_PRODUCT: &[u8; 12] = b"hid.product\0";
pub const N_PROP_HID_VERSION: &[u8; 12] = b"hid.version\0";
pub const N_PROP_HID_USAGE: &[u8; 10] = b"hid.usage\0";
pub const N_PROP_HID_DESCRIPTOR: &[u8; 15] = b"hid.descriptor\0";
pub const N_PROP_HID_TRANSPORT: &[u8; 14] = b"hid.transport\0";
pub const N_PROP_HID_RATE: &[u8; 9] = b"hid.rate\0";
pub const N_BUS_ACPI: &[u8; 5] = b"acpi\0";
pub const N_PROP_ACPI_ID: &[u8; 8] = b"acpi.id\0";
pub const N_PROP_ACPI_UID: &[u8; 9] = b"acpi.uid\0";
pub const N_PROP_ACPI_PATH: &[u8; 10] = b"acpi.path\0";
pub const N_PROP_ACPI_KIND: &[u8; 10] = b"acpi.kind\0";
pub const N_PROP_ACPI_TPM_START: &[u8; 15] = b"acpi.tpm-start\0";
pub const N_PROP_ACPI_TPM_CONTROL: &[u8; 17] = b"acpi.tpm-control\0";
pub const N_PROP_ACPI_TPM_PARAMS: &[u8; 16] = b"acpi.tpm-params\0";
pub const N_BUS_WMI: &[u8; 4] = b"wmi\0";
pub const N_PROP_WMI_GUID: &[u8; 9] = b"wmi.guid\0";
pub const N_PROP_WMI_OBJECT: &[u8; 11] = b"wmi.object\0";
pub const N_PROP_WMI_NOTIFY: &[u8; 11] = b"wmi.notify\0";
pub const N_PROP_WMI_INSTANCES: &[u8; 14] = b"wmi.instances\0";
pub const N_PROP_WMI_FLAGS: &[u8; 10] = b"wmi.flags\0";
pub const N_BUS_BOOT_SCREEN: &[u8; 12] = b"boot-screen\0";
pub const N_PROP_BOOT_SCREEN_WIDTH: &[u8; 18] = b"boot-screen.width\0";
pub const N_PROP_BOOT_SCREEN_HEIGHT: &[u8; 19] = b"boot-screen.height\0";
pub const N_PROP_BOOT_SCREEN_PITCH: &[u8; 18] = b"boot-screen.pitch\0";
pub const N_PROP_BOOT_SCREEN_FORMAT: &[u8; 19] = b"boot-screen.format\0";
pub const N_PROP_BOOT_SCREEN_ADDRESS: &[u8; 20] = b"boot-screen.address\0";
pub const N_PROP_BOOT_SCREEN_SIZE: &[u8; 17] = b"boot-screen.size\0";
pub const N_PROP_BOOT_SCREEN_OWNER: &[u8; 18] = b"boot-screen.owner\0";
pub const N_LANGUAGE_MACHINE_SETTING: &[u8; 17] = b"language.machine\0";
pub const N_LANGUAGE_UI_SETTING: &[u8; 12] = b"language.ui\0";
pub const N_LANGUAGE_REGION_SETTING: &[u8; 16] = b"language.region\0";
pub const N_LANGUAGE_DATE_ORDER_SETTING: &[u8; 20] = b"language.date-order\0";
pub const N_LANGUAGE_CLOCK_SETTING: &[u8; 15] = b"language.clock\0";
pub const N_LANGUAGE_NUMBER_SETTING: &[u8; 16] = b"language.number\0";
pub const N_SETTINGS_SERVICE: &[u8; 9] = b"settings\0";
pub const N_SETTINGS_QUERY_DECLARATIONS: &[u8; 13] = b"declarations\0";
pub const EDOM: u32 = 5;
pub const EILSEQ: u32 = 19;
pub const ERANGE: u32 = 13;
pub const __STDC_VERSION_FENV_H__: i64 = 202311;
pub const FE_INVALID: u32 = 1;
pub const FE_DIVBYZERO: u32 = 2;
pub const FE_OVERFLOW: u32 = 4;
pub const FE_UNDERFLOW: u32 = 8;
pub const FE_INEXACT: u32 = 16;
pub const FE_ALL_EXCEPT: u32 = 31;
pub const FE_TONEAREST: u32 = 0;
pub const FE_DOWNWARD: u32 = 1;
pub const FE_UPWARD: u32 = 2;
pub const FE_TOWARDZERO: u32 = 3;
pub const __STDC_VERSION_INTTYPES_H__: i64 = 202311;
pub const PRId8: &[u8; 4] = b"w8d\0";
pub const PRIdLEAST8: &[u8; 4] = b"w8d\0";
pub const PRIdFAST8: &[u8; 5] = b"wf8d\0";
pub const PRIi8: &[u8; 4] = b"w8i\0";
pub const PRIiLEAST8: &[u8; 4] = b"w8i\0";
pub const PRIiFAST8: &[u8; 5] = b"wf8i\0";
pub const PRIo8: &[u8; 4] = b"w8o\0";
pub const PRIoLEAST8: &[u8; 4] = b"w8o\0";
pub const PRIoFAST8: &[u8; 5] = b"wf8o\0";
pub const PRIu8: &[u8; 4] = b"w8u\0";
pub const PRIuLEAST8: &[u8; 4] = b"w8u\0";
pub const PRIuFAST8: &[u8; 5] = b"wf8u\0";
pub const PRIx8: &[u8; 4] = b"w8x\0";
pub const PRIxLEAST8: &[u8; 4] = b"w8x\0";
pub const PRIxFAST8: &[u8; 5] = b"wf8x\0";
pub const PRIX8: &[u8; 4] = b"w8X\0";
pub const PRIXLEAST8: &[u8; 4] = b"w8X\0";
pub const PRIXFAST8: &[u8; 5] = b"wf8X\0";
pub const PRIb8: &[u8; 4] = b"w8b\0";
pub const PRIbLEAST8: &[u8; 4] = b"w8b\0";
pub const PRIbFAST8: &[u8; 5] = b"wf8b\0";
pub const PRIB8: &[u8; 4] = b"w8B\0";
pub const PRIBLEAST8: &[u8; 4] = b"w8B\0";
pub const PRIBFAST8: &[u8; 5] = b"wf8B\0";
pub const PRId16: &[u8; 5] = b"w16d\0";
pub const PRIdLEAST16: &[u8; 5] = b"w16d\0";
pub const PRIdFAST16: &[u8; 6] = b"wf16d\0";
pub const PRIi16: &[u8; 5] = b"w16i\0";
pub const PRIiLEAST16: &[u8; 5] = b"w16i\0";
pub const PRIiFAST16: &[u8; 6] = b"wf16i\0";
pub const PRIo16: &[u8; 5] = b"w16o\0";
pub const PRIoLEAST16: &[u8; 5] = b"w16o\0";
pub const PRIoFAST16: &[u8; 6] = b"wf16o\0";
pub const PRIu16: &[u8; 5] = b"w16u\0";
pub const PRIuLEAST16: &[u8; 5] = b"w16u\0";
pub const PRIuFAST16: &[u8; 6] = b"wf16u\0";
pub const PRIx16: &[u8; 5] = b"w16x\0";
pub const PRIxLEAST16: &[u8; 5] = b"w16x\0";
pub const PRIxFAST16: &[u8; 6] = b"wf16x\0";
pub const PRIX16: &[u8; 5] = b"w16X\0";
pub const PRIXLEAST16: &[u8; 5] = b"w16X\0";
pub const PRIXFAST16: &[u8; 6] = b"wf16X\0";
pub const PRIb16: &[u8; 5] = b"w16b\0";
pub const PRIbLEAST16: &[u8; 5] = b"w16b\0";
pub const PRIbFAST16: &[u8; 6] = b"wf16b\0";
pub const PRIB16: &[u8; 5] = b"w16B\0";
pub const PRIBLEAST16: &[u8; 5] = b"w16B\0";
pub const PRIBFAST16: &[u8; 6] = b"wf16B\0";
pub const PRId32: &[u8; 5] = b"w32d\0";
pub const PRIdLEAST32: &[u8; 5] = b"w32d\0";
pub const PRIdFAST32: &[u8; 6] = b"wf32d\0";
pub const PRIi32: &[u8; 5] = b"w32i\0";
pub const PRIiLEAST32: &[u8; 5] = b"w32i\0";
pub const PRIiFAST32: &[u8; 6] = b"wf32i\0";
pub const PRIo32: &[u8; 5] = b"w32o\0";
pub const PRIoLEAST32: &[u8; 5] = b"w32o\0";
pub const PRIoFAST32: &[u8; 6] = b"wf32o\0";
pub const PRIu32: &[u8; 5] = b"w32u\0";
pub const PRIuLEAST32: &[u8; 5] = b"w32u\0";
pub const PRIuFAST32: &[u8; 6] = b"wf32u\0";
pub const PRIx32: &[u8; 5] = b"w32x\0";
pub const PRIxLEAST32: &[u8; 5] = b"w32x\0";
pub const PRIxFAST32: &[u8; 6] = b"wf32x\0";
pub const PRIX32: &[u8; 5] = b"w32X\0";
pub const PRIXLEAST32: &[u8; 5] = b"w32X\0";
pub const PRIXFAST32: &[u8; 6] = b"wf32X\0";
pub const PRIb32: &[u8; 5] = b"w32b\0";
pub const PRIbLEAST32: &[u8; 5] = b"w32b\0";
pub const PRIbFAST32: &[u8; 6] = b"wf32b\0";
pub const PRIB32: &[u8; 5] = b"w32B\0";
pub const PRIBLEAST32: &[u8; 5] = b"w32B\0";
pub const PRIBFAST32: &[u8; 6] = b"wf32B\0";
pub const PRId64: &[u8; 5] = b"w64d\0";
pub const PRIdLEAST64: &[u8; 5] = b"w64d\0";
pub const PRIdFAST64: &[u8; 6] = b"wf64d\0";
pub const PRIi64: &[u8; 5] = b"w64i\0";
pub const PRIiLEAST64: &[u8; 5] = b"w64i\0";
pub const PRIiFAST64: &[u8; 6] = b"wf64i\0";
pub const PRIo64: &[u8; 5] = b"w64o\0";
pub const PRIoLEAST64: &[u8; 5] = b"w64o\0";
pub const PRIoFAST64: &[u8; 6] = b"wf64o\0";
pub const PRIu64: &[u8; 5] = b"w64u\0";
pub const PRIuLEAST64: &[u8; 5] = b"w64u\0";
pub const PRIuFAST64: &[u8; 6] = b"wf64u\0";
pub const PRIx64: &[u8; 5] = b"w64x\0";
pub const PRIxLEAST64: &[u8; 5] = b"w64x\0";
pub const PRIxFAST64: &[u8; 6] = b"wf64x\0";
pub const PRIX64: &[u8; 5] = b"w64X\0";
pub const PRIXLEAST64: &[u8; 5] = b"w64X\0";
pub const PRIXFAST64: &[u8; 6] = b"wf64X\0";
pub const PRIb64: &[u8; 5] = b"w64b\0";
pub const PRIbLEAST64: &[u8; 5] = b"w64b\0";
pub const PRIbFAST64: &[u8; 6] = b"wf64b\0";
pub const PRIB64: &[u8; 5] = b"w64B\0";
pub const PRIBLEAST64: &[u8; 5] = b"w64B\0";
pub const PRIBFAST64: &[u8; 6] = b"wf64B\0";
pub const PRIdMAX: &[u8; 3] = b"jd\0";
pub const PRIdPTR: &[u8; 3] = b"ld\0";
pub const PRIiMAX: &[u8; 3] = b"ji\0";
pub const PRIiPTR: &[u8; 3] = b"li\0";
pub const PRIoMAX: &[u8; 3] = b"jo\0";
pub const PRIoPTR: &[u8; 3] = b"lo\0";
pub const PRIuMAX: &[u8; 3] = b"ju\0";
pub const PRIuPTR: &[u8; 3] = b"lu\0";
pub const PRIxMAX: &[u8; 3] = b"jx\0";
pub const PRIxPTR: &[u8; 3] = b"lx\0";
pub const PRIXMAX: &[u8; 3] = b"jX\0";
pub const PRIXPTR: &[u8; 3] = b"lX\0";
pub const PRIbMAX: &[u8; 3] = b"jb\0";
pub const PRIbPTR: &[u8; 3] = b"lb\0";
pub const PRIBMAX: &[u8; 3] = b"jB\0";
pub const PRIBPTR: &[u8; 3] = b"lB\0";
pub const SCNd8: &[u8; 4] = b"w8d\0";
pub const SCNdLEAST8: &[u8; 4] = b"w8d\0";
pub const SCNdFAST8: &[u8; 5] = b"wf8d\0";
pub const SCNi8: &[u8; 4] = b"w8i\0";
pub const SCNiLEAST8: &[u8; 4] = b"w8i\0";
pub const SCNiFAST8: &[u8; 5] = b"wf8i\0";
pub const SCNo8: &[u8; 4] = b"w8o\0";
pub const SCNoLEAST8: &[u8; 4] = b"w8o\0";
pub const SCNoFAST8: &[u8; 5] = b"wf8o\0";
pub const SCNu8: &[u8; 4] = b"w8u\0";
pub const SCNuLEAST8: &[u8; 4] = b"w8u\0";
pub const SCNuFAST8: &[u8; 5] = b"wf8u\0";
pub const SCNx8: &[u8; 4] = b"w8x\0";
pub const SCNxLEAST8: &[u8; 4] = b"w8x\0";
pub const SCNxFAST8: &[u8; 5] = b"wf8x\0";
pub const SCNb8: &[u8; 4] = b"w8b\0";
pub const SCNbLEAST8: &[u8; 4] = b"w8b\0";
pub const SCNbFAST8: &[u8; 5] = b"wf8b\0";
pub const SCNd16: &[u8; 5] = b"w16d\0";
pub const SCNdLEAST16: &[u8; 5] = b"w16d\0";
pub const SCNdFAST16: &[u8; 6] = b"wf16d\0";
pub const SCNi16: &[u8; 5] = b"w16i\0";
pub const SCNiLEAST16: &[u8; 5] = b"w16i\0";
pub const SCNiFAST16: &[u8; 6] = b"wf16i\0";
pub const SCNo16: &[u8; 5] = b"w16o\0";
pub const SCNoLEAST16: &[u8; 5] = b"w16o\0";
pub const SCNoFAST16: &[u8; 6] = b"wf16o\0";
pub const SCNu16: &[u8; 5] = b"w16u\0";
pub const SCNuLEAST16: &[u8; 5] = b"w16u\0";
pub const SCNuFAST16: &[u8; 6] = b"wf16u\0";
pub const SCNx16: &[u8; 5] = b"w16x\0";
pub const SCNxLEAST16: &[u8; 5] = b"w16x\0";
pub const SCNxFAST16: &[u8; 6] = b"wf16x\0";
pub const SCNb16: &[u8; 5] = b"w16b\0";
pub const SCNbLEAST16: &[u8; 5] = b"w16b\0";
pub const SCNbFAST16: &[u8; 6] = b"wf16b\0";
pub const SCNd32: &[u8; 5] = b"w32d\0";
pub const SCNdLEAST32: &[u8; 5] = b"w32d\0";
pub const SCNdFAST32: &[u8; 6] = b"wf32d\0";
pub const SCNi32: &[u8; 5] = b"w32i\0";
pub const SCNiLEAST32: &[u8; 5] = b"w32i\0";
pub const SCNiFAST32: &[u8; 6] = b"wf32i\0";
pub const SCNo32: &[u8; 5] = b"w32o\0";
pub const SCNoLEAST32: &[u8; 5] = b"w32o\0";
pub const SCNoFAST32: &[u8; 6] = b"wf32o\0";
pub const SCNu32: &[u8; 5] = b"w32u\0";
pub const SCNuLEAST32: &[u8; 5] = b"w32u\0";
pub const SCNuFAST32: &[u8; 6] = b"wf32u\0";
pub const SCNx32: &[u8; 5] = b"w32x\0";
pub const SCNxLEAST32: &[u8; 5] = b"w32x\0";
pub const SCNxFAST32: &[u8; 6] = b"wf32x\0";
pub const SCNb32: &[u8; 5] = b"w32b\0";
pub const SCNbLEAST32: &[u8; 5] = b"w32b\0";
pub const SCNbFAST32: &[u8; 6] = b"wf32b\0";
pub const SCNd64: &[u8; 5] = b"w64d\0";
pub const SCNdLEAST64: &[u8; 5] = b"w64d\0";
pub const SCNdFAST64: &[u8; 6] = b"wf64d\0";
pub const SCNi64: &[u8; 5] = b"w64i\0";
pub const SCNiLEAST64: &[u8; 5] = b"w64i\0";
pub const SCNiFAST64: &[u8; 6] = b"wf64i\0";
pub const SCNo64: &[u8; 5] = b"w64o\0";
pub const SCNoLEAST64: &[u8; 5] = b"w64o\0";
pub const SCNoFAST64: &[u8; 6] = b"wf64o\0";
pub const SCNu64: &[u8; 5] = b"w64u\0";
pub const SCNuLEAST64: &[u8; 5] = b"w64u\0";
pub const SCNuFAST64: &[u8; 6] = b"wf64u\0";
pub const SCNx64: &[u8; 5] = b"w64x\0";
pub const SCNxLEAST64: &[u8; 5] = b"w64x\0";
pub const SCNxFAST64: &[u8; 6] = b"wf64x\0";
pub const SCNb64: &[u8; 5] = b"w64b\0";
pub const SCNbLEAST64: &[u8; 5] = b"w64b\0";
pub const SCNbFAST64: &[u8; 6] = b"wf64b\0";
pub const SCNdMAX: &[u8; 3] = b"jd\0";
pub const SCNdPTR: &[u8; 3] = b"ld\0";
pub const SCNiMAX: &[u8; 3] = b"ji\0";
pub const SCNiPTR: &[u8; 3] = b"li\0";
pub const SCNoMAX: &[u8; 3] = b"jo\0";
pub const SCNoPTR: &[u8; 3] = b"lo\0";
pub const SCNuMAX: &[u8; 3] = b"ju\0";
pub const SCNuPTR: &[u8; 3] = b"lu\0";
pub const SCNxMAX: &[u8; 3] = b"jx\0";
pub const SCNxPTR: &[u8; 3] = b"lx\0";
pub const SCNbMAX: &[u8; 3] = b"jb\0";
pub const SCNbPTR: &[u8; 3] = b"lb\0";
pub const LC_ALL: u32 = 0;
pub const LC_COLLATE: u32 = 1;
pub const LC_CTYPE: u32 = 2;
pub const LC_MONETARY: u32 = 3;
pub const LC_NUMERIC: u32 = 4;
pub const LC_TIME: u32 = 5;
pub const __STDC_VERSION_MATH_H__: i64 = 202311;
pub const FP_INFINITE: u32 = 1;
pub const FP_NAN: u32 = 2;
pub const FP_NORMAL: u32 = 3;
pub const FP_SUBNORMAL: u32 = 4;
pub const FP_ZERO: u32 = 5;
pub const FP_INT_UPWARD: u32 = 0;
pub const FP_INT_DOWNWARD: u32 = 1;
pub const FP_INT_TOWARDZERO: u32 = 2;
pub const FP_INT_TONEARESTFROMZERO: u32 = 3;
pub const FP_INT_TONEAREST: u32 = 4;
pub const FP_FAST_FMA: u32 = 1;
pub const FP_FAST_FMAF: u32 = 1;
pub const FP_FAST_FMAL: u32 = 1;
pub const FP_ILOGB0: i64 = -9223372036854775808;
pub const FP_ILOGBNAN: u32 = 9223372036854775807;
pub const FP_LLOGB0: i64 = -9223372036854775808;
pub const FP_LLOGBNAN: i64 = 9223372036854775807;
pub const MATH_ERRNO: u32 = 1;
pub const MATH_ERREXCEPT: u32 = 2;
pub const math_errhandling: u32 = 2;
pub const __STDC_VERSION_SETJMP_H__: i64 = 202311;
pub const __STDC_VERSION_STDBIT_H__: i64 = 202311;
pub const __STDC_ENDIAN_LITTLE__: u32 = 1234;
pub const __STDC_ENDIAN_BIG__: u32 = 4321;
pub const __STDC_ENDIAN_NATIVE__: u32 = 1234;
pub const __STDC_VERSION_STDIO_H__: i64 = 202311;
pub const _IOFBF: u32 = 0;
pub const _IOLBF: u32 = 1;
pub const _IONBF: u32 = 2;
pub const BUFSIZ: u32 = 256;
pub const EOF: i64 = -1;
pub const FOPEN_MAX: u32 = 8;
pub const SEEK_SET: u32 = 0;
pub const SEEK_CUR: u32 = 1;
pub const SEEK_END: u32 = 2;
pub const _PRINTF_NAN_LEN_MAX: u32 = 0;
pub const __STDC_VERSION_STDLIB_H__: i64 = 202311;
pub const EXIT_FAILURE: u32 = 1;
pub const EXIT_SUCCESS: u32 = 0;
pub const RAND_MAX: u32 = 9223372036854775807;
pub const MB_CUR_MAX: u64 = 4;
pub const __STDC_VERSION_STRING_H__: i64 = 202311;
pub const __STDC_VERSION_THREADS_H__: i64 = 202311;
pub const TSS_DTOR_ITERATIONS: i64 = 9223372036854775807;
pub const __STDC_VERSION_TIME_H__: i64 = 202311;
pub const CLOCKS_PER_SEC: i64 = 1000000000;
pub const TIME_UTC: u32 = 1;
pub const TIME_MONOTONIC: u32 = 2;
pub const TIME_ACTIVE: u32 = 3;
pub const TIME_THREAD_ACTIVE: u32 = 4;
pub const __STDC_VERSION_UCHAR_H__: i64 = 202311;
pub const __STDC_VERSION_WCHAR_H__: i64 = 202311;
pub const __STDC_VERSION_WCTYPE_H__: i64 = 202311;
pub const WEOF: u64 = 18446744073709551615;
pub const N_FRAME_MAGIC: u64 = 76198110709326;
pub const N_ACCESS_DUPLICATE: u64 = 9223372036854775808;
pub const N_ACCESS_QUERY: u64 = 4611686018427387904;
pub const N_ACCESS_WATCH: u64 = 2305843009213693952;
pub const N_ACCESS_TRANSFER: u64 = 1152921504606846976;
pub const N_ACCESS_COMMON: u64 = 17293822569102704640;
pub const N_EVENT_CLOSED: u64 = 9223372036854775808;
pub const N_PROCESS_ACCESS_TERMINATE: u64 = 1;
pub const N_PROCESS_ACCESS_MEMORY: u64 = 2;
pub const N_PROCESS_ENDED: u64 = 1;
pub const N_THREAD_ACCESS_SCHEDULE: u64 = 1;
pub const N_THREAD_ENDED: u64 = 1;
pub const N_SCHEDULE_FAIR: u64 = 1;
pub const N_SCHEDULE_DEADLINE: u64 = 2;
pub const N_SCHEDULE_WEIGHT_NORMAL: u64 = 65536;
pub const N_TIMER_ACCESS_SET: u64 = 1;
pub const N_TIMER_FIRED: u64 = 1;
pub const N_EVENT_ACCESS_SIGNAL: u64 = 1;
pub const N_EVENT_SIGNALED: u64 = 1;
pub const N_MEMORY_NONE: u64 = 0;
pub const N_MEMORY_READ: u64 = 1;
pub const N_MEMORY_WRITE: u64 = 2;
pub const N_MEMORY_SHADOW_STACK: u64 = 4;
pub const N_RESERVE_WRITE_RECORD: u64 = 1;
pub const N_WRITTEN_RESET: u64 = 1;
pub const N_SECTION_ACCESS_READ: u64 = 1;
pub const N_SECTION_ACCESS_WRITE: u64 = 2;
pub const N_SECTION_ACCESS_REVOKE: u64 = 4;
pub const N_SECTION_REVOKED: u64 = 1;
pub const N_CACHE_DEFAULT: u64 = 0;
pub const N_CACHE_WRITE_BACK: u64 = 1;
pub const N_CACHE_WRITE_COMBINE: u64 = 2;
pub const N_CACHE_UNCACHED: u64 = 3;
pub const N_NUMA_ANY: u64 = 18446744073709551615;
pub const N_SECTION_COMMIT: u64 = 1;
pub const N_SECTION_WRITABLE: u64 = 2;
pub const N_PAGER_FAULTED: u64 = 1;
pub const N_CODE_TEXT: u64 = 1;
pub const N_CODE_CONSTANT: u64 = 2;
pub const N_CODE_DATA: u64 = 3;
pub const N_JOB_ACCESS_CREATE: u64 = 1;
pub const N_JOB_ACCESS_TERMINATE: u64 = 2;
pub const N_JOB_ACCESS_CONNECT: u64 = 4;
pub const N_JOB_FAULTED: u64 = 1;
pub const N_NS_PER_US: u64 = 1000;
pub const N_NS_PER_MS: u64 = 1000000;
pub const N_NS_PER_S: u64 = 1000000000;
pub const N_CLOCK_NEVER: u64 = 18446744073709551615;
pub const N_RTC_ZONE_MIN: i64 = -1440;
pub const N_RTC_ZONE_MAX: i64 = 1440;
pub const N_RTC_ZONE_UNSPECIFIED: i64 = 2047;
pub const N_STORE_ACCESS_READ: u64 = 1;
pub const N_STORE_ACCESS_WRITE: u64 = 2;
pub const N_STORE_ACCESS_LOAD: u64 = 4;
pub const N_STORE_ACCESS_LAUNCH: u64 = 8;
pub const N_STORE_ACCESS_MAKE_CODE: u64 = 16;
pub const N_STORE_ACCESS_SYSTEM: u64 = 32;
pub const N_STORE_ACCESS_ENTER: u64 = 64;
pub const N_STORE_CHANGED: u64 = 1;
pub const N_STORE_MOVED: u64 = 2;
pub const N_STORE_REMOVED: u64 = 4;
pub const N_STORE_CHANGED_BELOW: u64 = 8;
pub const N_STORE_OPEN_CREATE: u64 = 1;
pub const N_STORE_OPEN_NEW: u64 = 2;
pub const N_STORE_WHOLE: u64 = 18446744073709551615;
pub const N_CHANNEL_ACCESS_SEND: u64 = 1;
pub const N_CHANNEL_ACCESS_RECEIVE: u64 = 2;
pub const N_CHANNEL_RECEIVABLE: u64 = 1;
pub const N_CHANNEL_SENDABLE: u64 = 2;
pub const N_CHANNEL_PEEK: u64 = 1;
pub const N_CHANNEL_DISCARD: u64 = 2;
pub const N_PARALLEL_OFFLOAD: u64 = 1;
pub const N_POWER_ACCESS_ACT: u64 = 1;
pub const N_POWER_STATE_CHANGED: u64 = 1;
pub const N_POWER_EVENT_COUNTED: u64 = 2;
pub const N_DEVICE_RESOURCE_PREFETCHABLE: u64 = 1;
pub const N_DEVICE_GSI_LEVEL: u64 = 2;
pub const N_DEVICE_GSI_ACTIVE_LOW: u64 = 4;
pub const N_DEVICE_GSI_SHARED: u64 = 8;
pub const N_DEVICE_GSI_WAKE: u64 = 16;
pub const N_DEVICE_LINK_SHARED: u64 = 1;
pub const N_DEVICE_LINK_DEVICE_STARTS: u64 = 2;
pub const N_DEVICE_GPIO_INTERRUPT: u64 = 4;
pub const N_DEVICE_GPIO_EDGE: u64 = 8;
pub const N_DEVICE_GPIO_WAKE: u64 = 16;
pub const N_DEVICE_CPU_ANY: u64 = 18446744073709551615;
pub const N_DEVICE_REACH_PHYSICAL: u64 = 1;
pub const N_DEVICE_REACH_UNCONFIRMED: u64 = 2;
pub const N_DEVICE_REACH_INTERRUPTS: u64 = 4;
pub const N_DEVICE_LEDGER_ACCESS_CLAIM: u64 = 1;
pub const N_DEVICE_LEDGER_ACCESS_OPEN: u64 = 2;
pub const N_DEVICE_LEDGER_ACCESS_DRIVERS: u64 = 4;
pub const N_DEVICE_LEDGER_CHANGED: u64 = 1;
pub const N_DEVICE_INTERFACE_SIGNALED: u64 = 1;
pub const N_DEVICE_CLAIM_POWER_PENDING: u64 = 1;
pub const N_DEVICE_CLAIM_ACPI_PENDING: u64 = 2;
pub const N_DEVICE_CLAIM_INTERRUPT_PENDING: u64 = 4;
pub const N_DEVICE_CLAIM_DMA_CONTIGUOUS: u64 = 1;
pub const N_DEVICE_DMA_READ: u64 = 1;
pub const N_DEVICE_DMA_WRITE: u64 = 2;
pub const N_PCI_HAS_UPSTREAM: u64 = 1;
pub const N_PCI_BAR_MEMORY: u64 = 1;
pub const N_PCI_BAR_64BIT: u64 = 2;
pub const N_PCI_BAR_PREFETCH: u64 = 4;
pub const N_PCI_BAR_IO: u64 = 8;
pub const N_USB_DIR_IN: u64 = 128;
pub const N_USB_FRAME_NEXT: u64 = 18446744073709551615;
pub const N_USB_DESCRIPTOR_DEVICE: u64 = 1;
pub const N_USB_DESCRIPTOR_CONFIGURATION: u64 = 2;
pub const N_USB_DESCRIPTOR_STRING: u64 = 3;
pub const N_USB_DESCRIPTOR_INTERFACE: u64 = 4;
pub const N_USB_DESCRIPTOR_ENDPOINT: u64 = 5;
pub const N_USB_DESCRIPTOR_INTERFACE_ASSOCIATION: u64 = 11;
pub const N_USB_DESCRIPTOR_BOS: u64 = 15;
pub const N_USB_DESCRIPTOR_DEVICE_CAPABILITY: u64 = 16;
pub const N_USB_DESCRIPTOR_SS_COMPANION: u64 = 48;
pub const N_USB_DESCRIPTOR_SSP_ISO_COMPANION: u64 = 49;
pub const N_USB_REQUEST_GET_STATUS: u64 = 0;
pub const N_USB_REQUEST_CLEAR_FEATURE: u64 = 1;
pub const N_USB_REQUEST_SET_FEATURE: u64 = 3;
pub const N_USB_REQUEST_SET_ADDRESS: u64 = 5;
pub const N_USB_REQUEST_GET_DESCRIPTOR: u64 = 6;
pub const N_USB_REQUEST_SET_DESCRIPTOR: u64 = 7;
pub const N_USB_REQUEST_GET_CONFIGURATION: u64 = 8;
pub const N_USB_REQUEST_SET_CONFIGURATION: u64 = 9;
pub const N_USB_REQUEST_GET_INTERFACE: u64 = 10;
pub const N_USB_REQUEST_SET_INTERFACE: u64 = 11;
pub const N_USB_REQUEST_SET_SEL: u64 = 48;
pub const N_USB_REQUEST_SET_ISOCH_DELAY: u64 = 49;
pub const N_USB_FEATURE_ENDPOINT_HALT: u64 = 0;
pub const N_USB_FEATURE_FUNCTION_SUSPEND: u64 = 0;
pub const N_USB_FEATURE_DEVICE_REMOTE_WAKEUP: u64 = 1;
pub const N_USB_FEATURE_U1_ENABLE: u64 = 48;
pub const N_USB_FEATURE_U2_ENABLE: u64 = 49;
pub const N_USB_FUNCTION_REMOTE_WAKE: u64 = 2;
pub const N_USB_CONFIGURATION_REMOTE_WAKEUP: u64 = 32;
pub const N_USB_STATUS_FUNCTION_WAKE_CAPABLE: u64 = 1;
pub const N_USB_CAPABILITY_SUPERSPEED: u64 = 3;
pub const N_USB_CAPABILITY_SUPERSPEED_PLUS: u64 = 10;
pub const N_USB_TYPE_STANDARD: u64 = 0;
pub const N_USB_TYPE_CLASS: u64 = 32;
pub const N_USB_TYPE_VENDOR: u64 = 64;
pub const N_USB_TO_DEVICE: u64 = 0;
pub const N_USB_TO_INTERFACE: u64 = 1;
pub const N_USB_TO_ENDPOINT: u64 = 2;
pub const N_USB_TO_OTHER: u64 = 3;
pub const N_ACPI_KIND_DEVICE: u64 = 6;
pub const N_ACPI_KIND_THERMAL_ZONE: u64 = 13;
pub const N_WMI_EXPENSIVE: u64 = 1;
pub const N_WMI_METHOD: u64 = 2;
pub const N_WMI_STRING: u64 = 4;
pub const N_WMI_EVENT: u64 = 8;
pub const N_SETTING_SECRET: u64 = 1;
pub const N_SETTING_UNAVAILABLE: u64 = 2;
pub const N_SETTING_AUTOMATIC: u64 = 4;
pub const N_SETTING_TRIAL: u64 = 8;
pub const N_SETTING_RESTART: u64 = 16;
pub const N_SETTING_NO_APPLY: u64 = 32;
pub const N_SETTING_ROW_TRIAL: u64 = 1;
pub const mtx_plain: u32 = 0;
pub const mtx_recursive: u32 = 1;
pub const mtx_timed: u32 = 2;
pub const thrd_success: u32 = 0;
pub const thrd_busy: u32 = 1;
pub const thrd_error: u32 = 2;
pub const thrd_nomem: u32 = 3;
pub const thrd_timedout: u32 = 4;
pub type __builtin_va_list = *mut core::ffi::c_char;
pub type wchar_t = u32;
pub type uint_least32_t = u32;
pub type uint_least16_t = u16;
pub type intmax_t = core::ffi::c_long;
pub type uintmax_t = core::ffi::c_ulong;
pub type n_result = i64;
pub type n_handle = i64;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_text {
    pub utf8_ptr: *const u8,
    pub byte_len: u64,
}
impl Default for n_text {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_text>() == 16 && ::core::mem::align_of::<n_text>() == 8);
pub type n_error = core::ffi::c_long;
pub const N_ERR_NOT_FOUND: n_error = 1;
pub const N_ERR_EXISTS: n_error = 2;
pub const N_ERR_DENIED: n_error = 3;
pub const N_ERR_NO_MEMORY: n_error = 4;
pub const N_ERR_INVALID: n_error = 5;
pub const N_ERR_WRONG_TYPE: n_error = 6;
pub const N_ERR_NO_HANDLE: n_error = 7;
pub const N_ERR_BUSY: n_error = 8;
pub const N_ERR_NOT_READY: n_error = 9;
pub const N_ERR_CLOSED: n_error = 10;
pub const N_ERR_TIMEOUT: n_error = 11;
pub const N_ERR_CANCELLED: n_error = 12;
pub const N_ERR_TOO_LARGE: n_error = 13;
pub const N_ERR_NOT_EMPTY: n_error = 14;
pub const N_ERR_IO: n_error = 15;
pub const N_ERR_UNSUPPORTED: n_error = 16;
pub const N_ERR_BAD_ADDRESS: n_error = 17;
pub const N_ERR_NO_SPACE: n_error = 18;
pub const N_ERR_CORRUPT: n_error = 19;
pub const N_ERR_SUSPENDED: n_error = 20;
pub const N_ERR_STOPPED: n_error = 21;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_schema {
    pub lo: u64,
    pub hi: u64,
}
impl Default for n_schema {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_schema>() == 16 && ::core::mem::align_of::<n_schema>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_frame {
    pub magic: u64,
    pub header_bytes: u64,
    pub schema_lo: u64,
    pub schema_hi: u64,
    pub payload_bytes: u64,
    pub handle_count: u64,
    pub crc32c: u64,
}
impl Default for n_frame {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_frame>() == 56 && ::core::mem::align_of::<n_frame>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_frame_slice {
    pub at: u64,
    pub count: u64,
}
impl Default for n_frame_slice {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_frame_slice>() == 16 && ::core::mem::align_of::<n_frame_slice>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_frame_build {
    pub payload: *mut u8,
    pub used: u64,
    pub capacity: u64,
}
impl Default for n_frame_build {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_frame_build>() == 24 && ::core::mem::align_of::<n_frame_build>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_pack {
    pub block: *mut u8,
    pub bytes: u64,
    pub used: u64,
    pub element_bytes: u64,
    pub count: u64,
}
impl Default for n_pack {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_pack>() == 40 && ::core::mem::align_of::<n_pack>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_frames {
    pub params: *const n_frame,
    pub params_bytes: u64,
    pub answer: *mut n_frame,
    pub answer_bytes: u64,
}
impl Default for n_frames {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_frames>() == 32 && ::core::mem::align_of::<n_frames>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_type_answer {
    pub name: n_frame_slice,
    pub access: u64,
    pub rights: n_frame_slice,
}
impl Default for n_type_answer {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_type_answer>() == 40 && ::core::mem::align_of::<n_type_answer>() == 8);
#[repr(C)]
#[derive(Debug)]
pub struct n_image {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_range {
    pub address: u64,
    pub bytes: u64,
}
impl Default for n_range {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_range>() == 16 && ::core::mem::align_of::<n_range>() == 8);
pub type n_link_reason = core::ffi::c_ulong;
pub const N_LINK_LIBRARY: n_link_reason = 1;
pub const N_LINK_SYMBOL: n_link_reason = 2;
pub const N_LINK_SHAPE: n_link_reason = 3;
pub const N_LINK_AMBIGUOUS: n_link_reason = 4;
pub const N_LINK_CYCLE: n_link_reason = 5;
pub const N_LINK_KIND: n_link_reason = 6;
pub const N_LINK_RUNTIME: n_link_reason = 7;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_link_failure {
    pub reason: u64,
    pub image: n_frame_slice,
    pub library: n_frame_slice,
    pub symbol: n_frame_slice,
    pub shape: n_frame_slice,
}
impl Default for n_link_failure {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_link_failure>() == 72 && ::core::mem::align_of::<n_link_failure>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_startup_frame {
    pub bytes: u64,
    pub process: n_handle,
    pub thread: n_handle,
    pub job: n_handle,
    pub program: n_handle,
    pub system: n_handle,
    pub frame: *const n_frame,
    pub frame_bytes: u64,
    pub handles: *const n_handle,
    pub handle_count: u64,
}
impl Default for n_startup_frame {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_startup_frame>() == 80 && ::core::mem::align_of::<n_startup_frame>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_launch {
    pub bytes: u64,
    pub program: n_handle,
    pub job: n_handle,
    pub frame: *const n_frame,
    pub frame_bytes: u64,
    pub handles: *const n_handle,
    pub handle_count: u64,
    pub failure: *mut n_frame,
    pub failure_bytes: u64,
    pub image: n_text,
}
impl Default for n_launch {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_launch>() == 88 && ::core::mem::align_of::<n_launch>() == 8);
pub type n_process_op = core::ffi::c_ulong;
pub const N_PROCESS_ABORT: n_process_op = 10;
pub const N_PROCESS_TERMINATE: n_process_op = 11;
pub type n_process_end_kind = core::ffi::c_ulong;
pub const N_PROCESS_EXITED: n_process_end_kind = 1;
pub const N_PROCESS_ABORTED: n_process_end_kind = 2;
pub const N_PROCESS_FAULTED: n_process_end_kind = 3;
pub const N_PROCESS_EXHAUSTED: n_process_end_kind = 4;
pub const N_PROCESS_FOREIGN_CALL: n_process_end_kind = 5;
pub const N_PROCESS_STOPPED: n_process_end_kind = 6;
pub type n_process_resource = core::ffi::c_ulong;
pub const N_RESOURCE_STACK: n_process_resource = 1;
pub const N_RESOURCE_MEMORY: n_process_resource = 2;
pub type n_process_region = core::ffi::c_ulong;
pub const N_REGION_IMAGE: n_process_region = 1;
pub const N_REGION_STACK: n_process_region = 2;
pub const N_REGION_SECTION: n_process_region = 3;
pub const N_REGION_RESERVED: n_process_region = 4;
pub type n_process_stop = core::ffi::c_ulong;
pub const N_STOP_TERMINATED: n_process_stop = 1;
pub const N_STOP_JOB: n_process_stop = 2;
pub const N_STOP_POWER: n_process_stop = 3;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_process_end {
    pub kind: u64,
    pub thread: u64,
    pub pc: u64,
    pub cpu: u64,
    pub code: i64,
    pub exception: u64,
    pub error: u64,
    pub address: u64,
    pub resource: u64,
    pub region: u64,
    pub call: u64,
    pub stop: u64,
    pub by_volume: u64,
    pub by_node: u64,
}
impl Default for n_process_end {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_process_end>() == 112 && ::core::mem::align_of::<n_process_end>() == 8);
pub type n_fault_kind = core::ffi::c_ulong;
pub const N_FAULT_RETRY: n_fault_kind = 1;
pub const N_FAULT_ZERO: n_fault_kind = 2;
pub const N_FAULT_IMAGE: n_fault_kind = 3;
pub const N_FAULT_SECTION: n_fault_kind = 4;
pub const N_FAULT_REFUSED: n_fault_kind = 5;
pub const N_FAULT_NO_MEMORY: n_fault_kind = 6;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_fault_counts {
    pub kinds: n_frame_slice,
    pub made: u64,
    pub mapped: u64,
    pub waited: u64,
    pub ns: u64,
}
impl Default for n_fault_counts {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_fault_counts>() == 48 && ::core::mem::align_of::<n_fault_counts>() == 8);
pub type n_start_stage = core::ffi::c_ulong;
pub const N_START_REQUESTED: n_start_stage = 1;
pub const N_START_OPENED: n_start_stage = 2;
pub const N_START_PLACED: n_start_stage = 3;
pub const N_START_RUNNING: n_start_stage = 4;
pub const N_START_ENDED: n_start_stage = 5;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_process_usage {
    pub cpu_ns: u64,
    pub threads: u64,
    pub private_pages: u64,
    pub shared_pages: u64,
    pub first_private_pages: u64,
    pub first_shared_pages: u64,
    pub stages: n_frame_slice,
    pub faults: n_fault_counts,
}
impl Default for n_process_usage {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_process_usage>() == 112 && ::core::mem::align_of::<n_process_usage>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_process_info {
    pub number: u64,
    pub type_: n_frame_slice,
    pub volume_id: u64,
    pub node_id: u64,
}
impl Default for n_process_info {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_process_info>() == 40 && ::core::mem::align_of::<n_process_info>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_process_image {
    pub base: u64,
    pub span: u64,
    pub volume_id: u64,
    pub node_id: u64,
    pub resident_pages: u64,
}
impl Default for n_process_image {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_process_image>() == 40 && ::core::mem::align_of::<n_process_image>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_schedule {
    pub sched_class: u64,
    pub weight: u64,
    pub period_ns: u64,
    pub budget_ns: u64,
}
impl Default for n_schedule {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_schedule>() == 32 && ::core::mem::align_of::<n_schedule>() == 8);
pub type n_thread_op = core::ffi::c_ulong;
pub const N_THREAD_YIELD: n_thread_op = 2;
pub const N_THREAD_SCHEDULE: n_thread_op = 3;
pub const N_THREAD_NAME: n_thread_op = 4;
pub type n_thread_state = core::ffi::c_ulong;
pub const N_THREAD_RUNNABLE: n_thread_state = 1;
pub const N_THREAD_WAITING: n_thread_state = 2;
pub const N_THREAD_FINISHED: n_thread_state = 3;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_thread_info {
    pub number: u64,
    pub state: u64,
    pub cpu_ns: u64,
    pub schedule: n_schedule,
    pub throttles: u64,
    pub name: n_frame_slice,
}
impl Default for n_thread_info {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_thread_info>() == 80 && ::core::mem::align_of::<n_thread_info>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_thread_stack {
    pub base: u64,
    pub bytes: u64,
    pub shadow_base: u64,
    pub shadow_bytes: u64,
}
impl Default for n_thread_stack {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_thread_stack>() == 32 && ::core::mem::align_of::<n_thread_stack>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_thread_fault {
    pub address: u64,
    pub pc: u64,
    pub access: u64,
    pub kind: u64,
    pub time_ns: u64,
}
impl Default for n_thread_fault {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_thread_fault>() == 40 && ::core::mem::align_of::<n_thread_fault>() == 8);
pub type n_thread_entry = unsafe extern "C" fn(*mut core::ffi::c_void, n_handle);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_completion {
    pub key: u64,
    pub result: i64,
    pub info: u64,
    pub time_ns: u64,
}
impl Default for n_completion {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_completion>() == 32 && ::core::mem::align_of::<n_completion>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_io_sqe {
    pub op: u64,
    pub handle: n_handle,
    pub key: u64,
    pub flags: u64,
    pub args: [u64; 4],
}
impl Default for n_io_sqe {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_io_sqe>() == 64 && ::core::mem::align_of::<n_io_sqe>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_ring {
    pub produced: u64,
    pub consumed: u64,
    pub capacity: u64,
    pub entries: u64,
}
impl Default for n_ring {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_ring>() == 32 && ::core::mem::align_of::<n_ring>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_completion_queue_create {
    pub entries: u64,
    pub concurrency: u64,
}
impl Default for n_completion_queue_create {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_completion_queue_create>() == 16 && ::core::mem::align_of::<n_completion_queue_create>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_io_ring_create {
    pub entries: u64,
    pub cq: u64,
}
impl Default for n_io_ring_create {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_io_ring_create>() == 16 && ::core::mem::align_of::<n_io_ring_create>() == 8);
pub type n_io_ring_op = core::ffi::c_ulong;
pub const N_IO_RING_REGISTER: n_io_ring_op = 2;
pub const N_IO_RING_UNREGISTER: n_io_ring_op = 3;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_io_register {
    pub section: n_handle,
    pub offset: u64,
    pub bytes: u64,
}
impl Default for n_io_register {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_io_register>() == 24 && ::core::mem::align_of::<n_io_register>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_timer_create {
    pub deadline: u64,
    pub period: u64,
}
impl Default for n_timer_create {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_timer_create>() == 16 && ::core::mem::align_of::<n_timer_create>() == 8);
pub type n_timer_op = core::ffi::c_ulong;
pub const N_TIMER_SET: n_timer_op = 1;
pub type n_event_op = core::ffi::c_ulong;
pub const N_EVENT_SET: n_event_op = 1;
pub const N_EVENT_RESET: n_event_op = 2;
pub type n_section_kind = core::ffi::c_ulong;
pub const N_SECTION_MEMORY: n_section_kind = 1;
pub const N_SECTION_FILE: n_section_kind = 2;
pub const N_SECTION_VIEW: n_section_kind = 3;
pub const N_SECTION_COMPOSE: n_section_kind = 4;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_section_create {
    pub kind: u64,
    pub bytes: u64,
    pub flags: u64,
    pub source: u64,
    pub offset: u64,
    pub cache: u64,
    pub numa: u64,
    pub ranges: n_frame_slice,
}
impl Default for n_section_create {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_section_create>() == 72 && ::core::mem::align_of::<n_section_create>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_section_range {
    pub source: u64,
    pub offset: u64,
    pub bytes: u64,
}
impl Default for n_section_range {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_section_range>() == 24 && ::core::mem::align_of::<n_section_range>() == 8);
pub type n_section_op = core::ffi::c_ulong;
pub const N_SECTION_REVOKE: n_section_op = 2;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_section_info {
    pub kind: u64,
    pub bytes: u64,
    pub cache: u64,
}
impl Default for n_section_info {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_section_info>() == 24 && ::core::mem::align_of::<n_section_info>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_pager_create {
    pub bytes: u64,
}
impl Default for n_pager_create {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_pager_create>() == 8 && ::core::mem::align_of::<n_pager_create>() == 8);
pub type n_pager_op = core::ffi::c_ulong;
pub const N_PAGER_TAKE: n_pager_op = 1;
pub const N_PAGER_SUPPLY: n_pager_op = 2;
pub const N_PAGER_FAIL: n_pager_op = 3;
pub const N_PAGER_REVOKE: n_pager_op = 4;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_pager_fault {
    pub offset: u64,
    pub access: u64,
}
impl Default for n_pager_fault {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_pager_fault>() == 16 && ::core::mem::align_of::<n_pager_fault>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_pager_take {
    pub faults: *mut n_pager_fault,
    pub max: u64,
}
impl Default for n_pager_take {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_pager_take>() == 16 && ::core::mem::align_of::<n_pager_take>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_pager_supply {
    pub offset: u64,
    pub bytes: u64,
    pub source: n_handle,
    pub source_offset: u64,
    pub access: u64,
}
impl Default for n_pager_supply {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_pager_supply>() == 40 && ::core::mem::align_of::<n_pager_supply>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_pager_supplies {
    pub runs: *const n_pager_supply,
    pub count: u64,
}
impl Default for n_pager_supplies {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_pager_supplies>() == 16 && ::core::mem::align_of::<n_pager_supplies>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_pager_range {
    pub offset: u64,
    pub bytes: u64,
    pub access: u64,
}
impl Default for n_pager_range {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_pager_range>() == 24 && ::core::mem::align_of::<n_pager_range>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_sandbox_create {
    pub stack_bytes: u64,
}
impl Default for n_sandbox_create {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_sandbox_create>() == 8 && ::core::mem::align_of::<n_sandbox_create>() == 8);
pub type n_sandbox_op = core::ffi::c_ulong;
pub const N_SANDBOX_CODE_REMOVE: n_sandbox_op = 10;
pub const N_SANDBOX_ENTER: n_sandbox_op = 11;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_sandbox_enter {
    pub function: u64,
    pub args: [u64; 4],
}
impl Default for n_sandbox_enter {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_sandbox_enter>() == 40 && ::core::mem::align_of::<n_sandbox_enter>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_code_segment {
    pub offset: u64,
    pub bytes: u64,
    pub content: *const core::ffi::c_void,
    pub content_bytes: u64,
    pub kind: u64,
}
impl Default for n_code_segment {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_code_segment>() == 40 && ::core::mem::align_of::<n_code_segment>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_code_table {
    pub offset: u64,
    pub bytes: u64,
    pub entry_bytes: u64,
}
impl Default for n_code_table {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_code_table>() == 24 && ::core::mem::align_of::<n_code_table>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_code_fault {
    pub at: u64,
    pub resume: u64,
}
impl Default for n_code_fault {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_code_fault>() == 16 && ::core::mem::align_of::<n_code_fault>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_code_name {
    pub start: u64,
    pub bytes: u64,
    pub text: u64,
    pub text_bytes: u64,
}
impl Default for n_code_name {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_code_name>() == 32 && ::core::mem::align_of::<n_code_name>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_code_install {
    pub bytes: u64,
    pub address: u64,
    pub segments: *const n_code_segment,
    pub segment_count: u64,
    pub faults: n_code_table,
    pub unwind: n_code_table,
    pub unwind_descs: n_code_table,
    pub entries: n_code_table,
    pub names: n_code_table,
    pub text: n_code_table,
}
impl Default for n_code_install {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_code_install>() == 176 && ::core::mem::align_of::<n_code_install>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_job_create {
    pub cpu_bandwidth_ns: u64,
    pub dram_bytes: u64,
    pub cxl_bytes: u64,
    pub vram_bytes: u64,
    pub dma_pinned_bytes: u64,
    pub handles: u64,
    pub sched_class: u64,
}
impl Default for n_job_create {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_job_create>() == 56 && ::core::mem::align_of::<n_job_create>() == 8);
pub type n_job_op = core::ffi::c_ulong;
pub const N_JOB_TERMINATE: n_job_op = 1;
pub const N_JOB_CONNECT: n_job_op = 2;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_job_connect {
    pub volume_id: u64,
    pub node_id: u64,
    pub name: n_text,
}
impl Default for n_job_connect {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_job_connect>() == 32 && ::core::mem::align_of::<n_job_connect>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_job_usage {
    pub limit: n_job_create,
    pub cpu_ns: u64,
    pub dram_bytes: u64,
    pub cxl_bytes: u64,
    pub vram_bytes: u64,
    pub dma_pinned_bytes: u64,
    pub handles: u64,
}
impl Default for n_job_usage {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_job_usage>() == 104 && ::core::mem::align_of::<n_job_usage>() == 8);
pub type n_job_fault_kind = core::ffi::c_ulong;
pub const N_JOB_FAULT_PAGE: n_job_fault_kind = 1;
pub const N_JOB_FAULT_SHADOW_STACK: n_job_fault_kind = 2;
pub const N_JOB_FAULT_GPU_RESET: n_job_fault_kind = 3;
pub const N_JOB_FAULT_LIMIT: n_job_fault_kind = 4;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_job_fault {
    pub kind: u64,
    pub process: u64,
    pub address: u64,
    pub time_ns: u64,
}
impl Default for n_job_fault {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_job_fault>() == 32 && ::core::mem::align_of::<n_job_fault>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_job_process {
    pub number: u64,
    pub volume_id: u64,
    pub node_id: u64,
    pub threads: u64,
    pub cpu_ns: u64,
    pub private_pages: u64,
    pub started_ns: u64,
}
impl Default for n_job_process {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_job_process>() == 56 && ::core::mem::align_of::<n_job_process>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_job_cpus {
    pub detected: u64,
    pub online: u64,
    pub usable: u64,
    pub nodes: u64,
}
impl Default for n_job_cpus {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_job_cpus>() == 32 && ::core::mem::align_of::<n_job_cpus>() == 8);
#[repr(C)]
#[derive(Debug)]
pub struct n_time_zone {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_time_zone_offset {
    pub bytes: u64,
    pub seconds: i64,
    pub daylight_saving: i64,
    pub daylight: u64,
    pub abbreviation: n_text,
}
impl Default for n_time_zone_offset {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_time_zone_offset>() == 48 && ::core::mem::align_of::<n_time_zone_offset>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_store_open {
    pub flags: u64,
    pub type_: n_frame_slice,
    pub lifetime: u64,
    pub id: u64,
}
impl Default for n_store_open {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_store_open>() == 40 && ::core::mem::align_of::<n_store_open>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_store_info {
    pub type_: n_frame_slice,
    pub properties: n_frame_slice,
    pub name: n_frame_slice,
    pub volume_id: u64,
    pub node_id: u64,
    pub size: u64,
    pub created: i64,
    pub modified: i64,
    pub access: u64,
}
impl Default for n_store_info {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_store_info>() == 96 && ::core::mem::align_of::<n_store_info>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_store_path {
    pub path: n_frame_slice,
}
impl Default for n_store_path {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_store_path>() == 16 && ::core::mem::align_of::<n_store_path>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_store_volume {
    pub volume_id: u64,
    pub label: n_frame_slice,
    pub letter: n_frame_slice,
    pub total: u64,
    pub used: u64,
    pub available: u64,
    pub block: u64,
    pub reason: n_frame_slice,
    pub error: i64,
}
impl Default for n_store_volume {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_store_volume>() == 96 && ::core::mem::align_of::<n_store_volume>() == 8);
pub type n_store_op = core::ffi::c_ulong;
pub const N_STORE_REMOVE: n_store_op = 1;
pub const N_STORE_MOVE: n_store_op = 2;
pub const N_STORE_REPLACE: n_store_op = 3;
pub const N_STORE_UPDATE: n_store_op = 4;
pub const N_STORE_SET_MODIFIED: n_store_op = 5;
pub const N_STORE_REWRITE: n_store_op = 6;
pub const N_STORE_SHARED: n_store_op = 7;
pub const N_STORE_LIST: n_store_op = 8;
pub const N_STORE_READ: n_store_op = 9;
pub const N_STORE_WRITE: n_store_op = 10;
pub const N_STORE_SET_SIZE: n_store_op = 11;
pub const N_STORE_APPEND: n_store_op = 12;
pub const N_STORE_COMMIT: n_store_op = 13;
pub const N_STORE_LOCK: n_store_op = 14;
pub const N_STORE_UNLOCK: n_store_op = 15;
pub const N_STORE_GET: n_store_op = 16;
pub const N_STORE_PUT: n_store_op = 17;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_store_name {
    pub name: n_text,
}
impl Default for n_store_name {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_store_name>() == 16 && ::core::mem::align_of::<n_store_name>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_store_move {
    pub name: n_text,
    pub to: n_handle,
    pub to_name: n_text,
}
impl Default for n_store_move {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_store_move>() == 40 && ::core::mem::align_of::<n_store_move>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_store_shared {
    pub key: n_text,
    pub bytes: u64,
}
impl Default for n_store_shared {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_store_shared>() == 24 && ::core::mem::align_of::<n_store_shared>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_store_child {
    pub name: n_frame_slice,
    pub type_: n_frame_slice,
    pub node_id: u64,
    pub size: u64,
    pub created: i64,
    pub modified: i64,
}
impl Default for n_store_child {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_store_child>() == 64 && ::core::mem::align_of::<n_store_child>() == 8);
pub type n_channel_op = core::ffi::c_ulong;
pub const N_CHANNEL_SEND: n_channel_op = 1;
pub const N_CHANNEL_RECEIVE: n_channel_op = 2;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_channel_receive {
    pub buffer: *mut n_frame,
    pub bytes: u64,
    pub flags: u64,
}
impl Default for n_channel_receive {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_channel_receive>() == 24 && ::core::mem::align_of::<n_channel_receive>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_stack_point {
    pub stack: u64,
    pub shadow: u64,
}
impl Default for n_stack_point {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_stack_point>() == 16 && ::core::mem::align_of::<n_stack_point>() == 8);
pub type n_stack_entry = unsafe extern "C" fn(*mut core::ffi::c_void);
pub type n_parallel_fn = unsafe extern "C" fn(u64, *mut core::ffi::c_void);
pub type n_parallel_service_fn = unsafe extern "C" fn(*mut core::ffi::c_void);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_parallel_stats {
    pub bytes: u64,
    pub runs: u64,
    pub items: u64,
    pub helper_items: u64,
    pub work: u64,
    pub helper_work: u64,
    pub wall_ns: u64,
    pub worker_ns: u64,
    pub helper_ns: u64,
    pub sampled_cpus: u64,
    pub sampled_helper_cpus: u64,
}
impl Default for n_parallel_stats {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_parallel_stats>() == 88 && ::core::mem::align_of::<n_parallel_stats>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_parallel_run {
    pub bytes: u64,
    pub flags: u64,
    pub count: u64,
    pub fn_: ::core::option::Option<n_parallel_fn>,
    pub context: *mut core::ffi::c_void,
    pub service: ::core::option::Option<n_parallel_service_fn>,
    pub service_context: *mut core::ffi::c_void,
    pub stats: *mut n_parallel_stats,
}
impl Default for n_parallel_run {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_parallel_run>() == 64 && ::core::mem::align_of::<n_parallel_run>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_unwind_exception {
    pub language: u64,
    pub target: u64,
}
impl Default for n_unwind_exception {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_unwind_exception>() == 16 && ::core::mem::align_of::<n_unwind_exception>() == 8);
pub type n_unwind_matcher = unsafe extern "C" fn(*mut n_unwind_exception, *const core::ffi::c_void) -> u64;
pub type n_unwind_discarder = unsafe extern "C" fn(*mut n_unwind_exception);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_service_result {
    pub tag: u64,
    pub result: i64,
}
impl Default for n_service_result {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_service_result>() == 16 && ::core::mem::align_of::<n_service_result>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_service_query {
    pub tag: u64,
    pub name: n_frame_slice,
}
impl Default for n_service_query {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_service_query>() == 24 && ::core::mem::align_of::<n_service_query>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_service_start {
    pub name: n_frame_slice,
    pub handles: n_frame_slice,
    pub device: u64,
    pub claim: u64,
}
impl Default for n_service_start {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_service_start>() == 48 && ::core::mem::align_of::<n_service_start>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_service_request {
    pub volume_id: u64,
    pub node_id: u64,
    pub name: n_frame_slice,
    pub from_volume_id: u64,
    pub from_node_id: u64,
    pub from_process: u64,
}
impl Default for n_service_request {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_service_request>() == 56 && ::core::mem::align_of::<n_service_request>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_service_ready {
    pub ports: n_frame_slice,
}
impl Default for n_service_ready {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_service_ready>() == 16 && ::core::mem::align_of::<n_service_ready>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_service_session {
    pub session: u64,
    pub user: u64,
    pub admin: u64,
}
impl Default for n_service_session {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_service_session>() == 24 && ::core::mem::align_of::<n_service_session>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_service_handle {
    pub index: u64,
}
impl Default for n_service_handle {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_service_handle>() == 8 && ::core::mem::align_of::<n_service_handle>() == 8);
pub type n_file_ask_kind = core::ffi::c_ulong;
pub const N_FILE_ASK_OPEN: n_file_ask_kind = 1;
pub const N_FILE_ASK_OPEN_MANY: n_file_ask_kind = 2;
pub const N_FILE_ASK_SAVE: n_file_ask_kind = 3;
pub const N_FILE_ASK_FOLDER: n_file_ask_kind = 4;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_file_choice {
    pub handle: n_handle,
    pub folder: n_handle,
    pub path: n_text,
}
impl Default for n_file_choice {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_file_choice>() == 32 && ::core::mem::align_of::<n_file_choice>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_program_action {
    pub action: n_frame_slice,
}
impl Default for n_program_action {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_program_action>() == 16 && ::core::mem::align_of::<n_program_action>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_program_open_items {
    pub items: n_frame_slice,
}
impl Default for n_program_open_items {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_program_open_items>() == 16 && ::core::mem::align_of::<n_program_open_items>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_program_item {
    pub handle: u64,
    pub folder: u64,
    pub path: n_frame_slice,
    pub address: n_frame_slice,
}
impl Default for n_program_item {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_program_item>() == 48 && ::core::mem::align_of::<n_program_item>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_open_item {
    pub handle: n_handle,
    pub folder: n_handle,
    pub address: n_text,
}
impl Default for n_open_item {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_open_item>() == 32 && ::core::mem::align_of::<n_open_item>() == 8);
pub type n_service_state = core::ffi::c_ulong;
pub const N_SERVICE_STOPPED: n_service_state = 0;
pub const N_SERVICE_WAITING: n_service_state = 1;
pub const N_SERVICE_STARTING: n_service_state = 2;
pub const N_SERVICE_RUNNING: n_service_state = 3;
pub const N_SERVICE_BACKOFF: n_service_state = 4;
pub const N_SERVICE_FAILED: n_service_state = 5;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_service_status {
    pub volume_id: u64,
    pub node_id: u64,
    pub name: n_text,
    pub instance: u64,
    pub enabled: u64,
    pub start: n_text,
    pub state: u64,
    pub restarts: u64,
    pub restarts_allowed: u64,
    pub process: u64,
    pub failure: i64,
    pub state_since: u64,
    pub last_end: n_process_end,
}
impl Default for n_service_status {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_service_status>() == 224 && ::core::mem::align_of::<n_service_status>() == 8);
pub type n_services_action = core::ffi::c_ulong;
pub const N_SERVICES_START: n_services_action = 1;
pub const N_SERVICES_STOP: n_services_action = 2;
pub const N_SERVICES_RESTART: n_services_action = 3;
pub const N_SERVICES_ENABLE: n_services_action = 4;
pub const N_SERVICES_DISABLE: n_services_action = 5;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_account {
    pub user: u64,
    pub admin: u64,
    pub auto_login: u64,
    pub has_password: u64,
    pub volume_id: u64,
    pub node_id: u64,
    pub name: n_text,
}
impl Default for n_account {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_account>() == 64 && ::core::mem::align_of::<n_account>() == 8);
pub type n_power_action = core::ffi::c_ulong;
pub const N_POWER_OFF: n_power_action = 1;
pub const N_POWER_REBOOT: n_power_action = 2;
pub const N_POWER_SLEEP: n_power_action = 3;
pub const N_POWER_HIBERNATE: n_power_action = 4;
pub type n_power_op = core::ffi::c_ulong;
pub const N_POWER_ACT: n_power_op = 1;
pub const N_POWER_SAY: n_power_op = 2;
pub const N_POWER_CANCEL: n_power_op = 3;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_power_act {
    pub action: u64,
    pub deadline: u64,
}
impl Default for n_power_act {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_power_act>() == 16 && ::core::mem::align_of::<n_power_act>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_power_say {
    pub stage: u64,
    pub action: u64,
    pub forceable: u64,
    pub detail: n_text,
}
impl Default for n_power_say {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_power_say>() == 40 && ::core::mem::align_of::<n_power_say>() == 8);
pub type n_power_stage = core::ffi::c_ulong;
pub const N_POWER_IDLE: n_power_stage = 0;
pub const N_POWER_CLOSING: n_power_stage = 1;
pub const N_POWER_CANCELLED: n_power_stage = 2;
pub const N_POWER_STOPPING: n_power_stage = 3;
pub const N_POWER_SAVING: n_power_stage = 4;
pub const N_POWER_REFUSED: n_power_stage = 5;
pub const N_POWER_FAILED: n_power_stage = 6;
pub const N_POWER_DEVICE_LOST: n_power_stage = 7;
pub const N_POWER_AWAKE: n_power_stage = 8;
pub const N_POWER_PROTECTING: n_power_stage = 9;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_power_state {
    pub serial: u64,
    pub stage: u64,
    pub action: u64,
    pub reason: n_frame_slice,
    pub forceable: u64,
    pub can_sleep: u64,
    pub can_hibernate: u64,
    pub detail: n_frame_slice,
}
impl Default for n_power_state {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_power_state>() == 80 && ::core::mem::align_of::<n_power_state>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_power_ask {
    pub cause: n_frame_slice,
    pub count: u64,
}
impl Default for n_power_ask {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_power_ask>() == 24 && ::core::mem::align_of::<n_power_ask>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_power_events {
    pub button_presses: u64,
    pub sleep_button_presses: u64,
    pub lid_changes: u64,
    pub wakes: u64,
    pub asks: n_frame_slice,
    pub last_wake_ns: u64,
    pub last_input_ns: u64,
    pub last_cause: n_frame_slice,
    pub lid_present: u64,
    pub lid_closed: u64,
    pub can_sleep: u64,
    pub can_hibernate: u64,
    pub cooling_policy: u64,
}
impl Default for n_power_events {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_power_events>() == 120 && ::core::mem::align_of::<n_power_events>() == 8);
pub type n_device_type = core::ffi::c_ulong;
pub const N_DEVICE_TYPE_NUMBER: n_device_type = 1;
pub const N_DEVICE_TYPE_TEXT: n_device_type = 2;
pub const N_DEVICE_TYPE_BYTES: n_device_type = 3;
pub const N_DEVICE_TYPE_RULE: n_device_type = 4;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_prop {
    pub name_at: u64,
    pub type_: u64,
    pub value: u64,
    pub size: u64,
}
impl Default for n_device_prop {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_prop>() == 32 && ::core::mem::align_of::<n_device_prop>() == 8);
pub type n_device_resource_kind = core::ffi::c_ulong;
pub const N_DEVICE_RESOURCE_MEMORY: n_device_resource_kind = 0;
pub const N_DEVICE_RESOURCE_PORT: n_device_resource_kind = 1;
pub const N_DEVICE_RESOURCE_GSI: n_device_resource_kind = 2;
pub const N_DEVICE_RESOURCE_BUS_NUMBERS: n_device_resource_kind = 3;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_resource {
    pub kind: u64,
    pub slot: u64,
    pub flags: u64,
    pub base: u64,
    pub size: u64,
}
impl Default for n_device_resource {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_resource>() == 40 && ::core::mem::align_of::<n_device_resource>() == 8);
pub type n_device_link = core::ffi::c_ulong;
pub const N_DEVICE_LINK_GPIO: n_device_link = 0;
pub const N_DEVICE_LINK_I2C: n_device_link = 1;
pub const N_DEVICE_LINK_SPI: n_device_link = 2;
pub const N_DEVICE_LINK_UART: n_device_link = 3;
pub const N_DEVICE_LINK_CSI2: n_device_link = 4;
pub type n_device_gpio_polarity = core::ffi::c_ulong;
pub const N_DEVICE_GPIO_ACTIVE_HIGH: n_device_gpio_polarity = 0;
pub const N_DEVICE_GPIO_ACTIVE_LOW: n_device_gpio_polarity = 1;
pub const N_DEVICE_GPIO_ACTIVE_BOTH: n_device_gpio_polarity = 2;
pub type n_device_gpio_pull = core::ffi::c_ulong;
pub const N_DEVICE_GPIO_PULL_DEFAULT: n_device_gpio_pull = 0;
pub const N_DEVICE_GPIO_PULL_UP: n_device_gpio_pull = 1;
pub const N_DEVICE_GPIO_PULL_DOWN: n_device_gpio_pull = 2;
pub const N_DEVICE_GPIO_PULL_NONE: n_device_gpio_pull = 3;
pub type n_device_gpio_restriction = core::ffi::c_ulong;
pub const N_DEVICE_GPIO_IO_ANY: n_device_gpio_restriction = 0;
pub const N_DEVICE_GPIO_IO_INPUT: n_device_gpio_restriction = 1;
pub const N_DEVICE_GPIO_IO_OUTPUT: n_device_gpio_restriction = 2;
pub const N_DEVICE_GPIO_IO_PRESERVE: n_device_gpio_restriction = 3;
pub type n_device_uart_parity = core::ffi::c_ulong;
pub const N_DEVICE_UART_PARITY_NONE: n_device_uart_parity = 0;
pub const N_DEVICE_UART_PARITY_EVEN: n_device_uart_parity = 1;
pub const N_DEVICE_UART_PARITY_ODD: n_device_uart_parity = 2;
pub const N_DEVICE_UART_PARITY_MARK: n_device_uart_parity = 3;
pub const N_DEVICE_UART_PARITY_SPACE: n_device_uart_parity = 4;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_gpio_connection {
    pub polarity: u64,
    pub pull: u64,
    pub restriction: u64,
    pub drive_strength: u64,
    pub debounce: u64,
    pub pin_first: u64,
    pub pin_count: u64,
}
impl Default for n_device_gpio_connection {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_gpio_connection>() == 56 && ::core::mem::align_of::<n_device_gpio_connection>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_i2c_connection {
    pub speed: u64,
    pub address: u64,
    pub ten_bit: u64,
}
impl Default for n_device_i2c_connection {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_i2c_connection>() == 24 && ::core::mem::align_of::<n_device_i2c_connection>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_spi_connection {
    pub speed: u64,
    pub select: u64,
    pub bits: u64,
    pub three_wire: u64,
    pub select_high: u64,
    pub phase_second: u64,
    pub clock_high: u64,
}
impl Default for n_device_spi_connection {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_spi_connection>() == 56 && ::core::mem::align_of::<n_device_spi_connection>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_uart_connection {
    pub baud: u64,
    pub rx_fifo: u64,
    pub tx_fifo: u64,
    pub data_bits: u64,
    pub stop_bits: u64,
    pub parity: u64,
    pub flow: u64,
    pub lines: u64,
    pub big_endian: u64,
}
impl Default for n_device_uart_connection {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_uart_connection>() == 72 && ::core::mem::align_of::<n_device_uart_connection>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_csi2_connection {
    pub phy: u64,
    pub local_port: u64,
}
impl Default for n_device_csi2_connection {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_csi2_connection>() == 16 && ::core::mem::align_of::<n_device_csi2_connection>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_connection {
    pub link: u64,
    pub slot: u64,
    pub provider: u64,
    pub instance: u64,
    pub flags: u64,
    pub anon1: n_device_connection_anon1,
}
impl Default for n_device_connection {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_connection>() == 112 && ::core::mem::align_of::<n_device_connection>() == 8);
#[repr(C)]
#[derive(Copy, Clone)]
pub union n_device_connection_anon1 {
    pub gpio: n_device_gpio_connection,
    pub i2c: n_device_i2c_connection,
    pub spi: n_device_spi_connection,
    pub uart: n_device_uart_connection,
    pub csi2: n_device_csi2_connection,
}
impl Default for n_device_connection_anon1 {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
impl ::core::fmt::Debug for n_device_connection_anon1 {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.write_str("n_device_connection_anon1")
    }
}
pub type n_device_state = core::ffi::c_ulong;
pub const N_DEVICE_STATE_UNBOUND: n_device_state = 0;
pub const N_DEVICE_STATE_ATTACHING: n_device_state = 1;
pub const N_DEVICE_STATE_RUNNING: n_device_state = 2;
pub const N_DEVICE_STATE_FAILED: n_device_state = 3;
pub const N_DEVICE_STATE_DETACHING: n_device_state = 4;
pub const N_DEVICE_STATE_REMOVED: n_device_state = 5;
pub const N_DEVICE_STATE_WAITING: n_device_state = 6;
pub const N_DEVICE_STATE_RECOVERING: n_device_state = 7;
pub const N_DEVICE_STATE_UNRECOVERED: n_device_state = 8;
pub const N_DEVICE_STATE_HELD: n_device_state = 9;
pub const N_DEVICE_STATE_REFUSED: n_device_state = 10;
pub type n_device_why = core::ffi::c_ulong;
pub const N_DEVICE_WHY_NONE: n_device_why = 0;
pub const N_DEVICE_WHY_BUS_BUSY: n_device_why = 1;
pub const N_DEVICE_WHY_GROUP_CLAIM: n_device_why = 2;
pub const N_DEVICE_WHY_GROUP_KERNEL: n_device_why = 3;
pub const N_DEVICE_WHY_RESETTING: n_device_why = 4;
pub const N_DEVICE_WHY_INITIALIZING: n_device_why = 5;
pub const N_DEVICE_WHY_PAUSED: n_device_why = 6;
pub const N_DEVICE_WHY_NO_RESET: n_device_why = 7;
pub const N_DEVICE_WHY_SCOPE_HOLDER: n_device_why = 8;
pub const N_DEVICE_WHY_FIRMWARE_SLOT: n_device_why = 9;
pub const N_DEVICE_WHY_MACHINE_BELOW: n_device_why = 10;
pub const N_DEVICE_WHY_NO_ANSWER: n_device_why = 11;
pub const N_DEVICE_WHY_RESET_NO_EFFECT: n_device_why = 12;
pub const N_DEVICE_WHY_FIRMWARE_HELD: n_device_why = 13;
pub const N_DEVICE_WHY_DMA_UNSAFE: n_device_why = 14;
pub type n_device_start = core::ffi::c_ulong;
pub const N_DEVICE_START_FIRMWARE: n_device_start = 0;
pub const N_DEVICE_START_STOPPED: n_device_start = 1;
pub const N_DEVICE_START_AFTER_FUNCTION_RESET: n_device_start = 2;
pub const N_DEVICE_START_AFTER_BUS_RESET: n_device_start = 3;
pub type n_device_power = core::ffi::c_ulong;
pub const N_DEVICE_D0: n_device_power = 0;
pub const N_DEVICE_D3HOT: n_device_power = 1;
pub const N_DEVICE_D3COLD: n_device_power = 2;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_offer {
    pub kind_at: u64,
    pub instance: u64,
    pub label_at: u64,
}
impl Default for n_device_offer {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_offer>() == 24 && ::core::mem::align_of::<n_device_offer>() == 8);
pub type n_device_layer_place = core::ffi::c_ulong;
pub const N_DEVICE_LAYER_UPPER: n_device_layer_place = 1;
pub const N_DEVICE_LAYER_LOWER: n_device_layer_place = 2;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_layer {
    pub place: u64,
    pub name_at: u64,
}
impl Default for n_device_layer {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_layer>() == 16 && ::core::mem::align_of::<n_device_layer>() == 8);
pub type n_device_irq_way = core::ffi::c_ulong;
pub const N_DEVICE_IRQ_MESSAGE: n_device_irq_way = 0;
pub const N_DEVICE_IRQ_LINE: n_device_irq_way = 1;
pub const N_DEVICE_IRQ_GPIO: n_device_irq_way = 2;
pub const N_DEVICE_IRQ_CHILD: n_device_irq_way = 3;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_interrupt {
    pub name_at: u64,
    pub way: u64,
    pub cpu: u64,
    pub remapped: u64,
    pub delivered: u64,
    pub unanswered: u64,
    pub held: u64,
    pub faults: u64,
}
impl Default for n_device_interrupt {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_interrupt>() == 64 && ::core::mem::align_of::<n_device_interrupt>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device {
    pub bytes: u64,
    pub record_bytes: u64,
    pub id: u64,
    pub generation: u64,
    pub parent: u64,
    pub bus_at: u64,
    pub state: u64,
    pub reason: i64,
    pub power: u64,
    pub numa: u64,
    pub props: n_frame_slice,
    pub offers: n_frame_slice,
    pub depends: n_frame_slice,
    pub connections: n_frame_slice,
    pub layers: n_frame_slice,
    pub interrupts: n_frame_slice,
    pub name_at: u64,
    pub location_at: u64,
    pub driver_at: u64,
    pub reach: u64,
    pub why: u64,
    pub why_device: u64,
}
impl Default for n_device {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device>() == 224 && ::core::mem::align_of::<n_device>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_list_head {
    pub bytes: u64,
    pub generation: u64,
    pub count: u64,
    pub full: u64,
}
impl Default for n_device_list_head {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_list_head>() == 32 && ::core::mem::align_of::<n_device_list_head>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_term {
    pub type_: u64,
    pub name: *const core::ffi::c_char,
    pub name_bytes: u64,
    pub value: u64,
    pub mask: u64,
    pub data: *const core::ffi::c_void,
    pub data_bytes: u64,
}
impl Default for n_device_term {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_term>() == 56 && ::core::mem::align_of::<n_device_term>() == 8);
pub type n_device_ledger_op = core::ffi::c_ulong;
pub const N_DEVICE_LEDGER_READ: n_device_ledger_op = 1;
pub const N_DEVICE_LEDGER_CLAIM: n_device_ledger_op = 2;
pub const N_DEVICE_LEDGER_DRIVERS: n_device_ledger_op = 3;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_ledger_read {
    pub since: u64,
    pub out: *mut u8,
    pub bytes: u64,
}
impl Default for n_device_ledger_read {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_ledger_read>() == 24 && ::core::mem::align_of::<n_device_ledger_read>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_ledger_driver {
    pub name: n_text,
    pub rules: *const n_device_term,
    pub term_count: u64,
}
impl Default for n_device_ledger_driver {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_ledger_driver>() == 32 && ::core::mem::align_of::<n_device_ledger_driver>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_ledger_drivers {
    pub drivers: *const n_device_ledger_driver,
    pub count: u64,
}
impl Default for n_device_ledger_drivers {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_ledger_drivers>() == 16 && ::core::mem::align_of::<n_device_ledger_drivers>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_ledger_open {
    pub device: u64,
}
impl Default for n_device_ledger_open {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_ledger_open>() == 8 && ::core::mem::align_of::<n_device_ledger_open>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_cpu_interrupts {
    pub stray: u64,
    pub unused_source: u64,
    pub send_unaccepted: u64,
    pub receive_unaccepted: u64,
    pub illegal_vector: u64,
    pub illegal_register: u64,
}
impl Default for n_cpu_interrupts {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_cpu_interrupts>() == 48 && ::core::mem::align_of::<n_cpu_interrupts>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_call {
    pub op: u64,
    pub in_: *const u8,
    pub in_size: u64,
    pub out: *mut u8,
    pub out_size: u64,
    pub used: u64,
}
impl Default for n_device_call {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_call>() == 48 && ::core::mem::align_of::<n_device_call>() == 8);
pub type n_device_interface_op = core::ffi::c_ulong;
pub const N_DEVICE_INTERFACE_CALL: n_device_interface_op = 1;
pub const N_DEVICE_INTERFACE_MAP: n_device_interface_op = 2;
pub type n_device_claim_op = core::ffi::c_ulong;
pub const N_DEVICE_CLAIM_END_DIRTY: n_device_claim_op = 1;
pub const N_DEVICE_CLAIM_RESOURCES: n_device_claim_op = 2;
pub const N_DEVICE_CLAIM_MAP: n_device_claim_op = 3;
pub const N_DEVICE_CLAIM_INTERRUPTS: n_device_claim_op = 4;
pub const N_DEVICE_CLAIM_INTERRUPT_TAKE: n_device_claim_op = 5;
pub const N_DEVICE_CLAIM_BUS_CALL: n_device_claim_op = 6;
pub const N_DEVICE_CLAIM_OFFER: n_device_claim_op = 7;
pub const N_DEVICE_CLAIM_OFFER_WITHDRAW: n_device_claim_op = 8;
pub const N_DEVICE_CLAIM_POWER_TAKE: n_device_claim_op = 9;
pub const N_DEVICE_CLAIM_POWER_DONE: n_device_claim_op = 10;
pub const N_DEVICE_CLAIM_ACPI_EVAL: n_device_claim_op = 11;
pub const N_DEVICE_CLAIM_ACPI_NOTIFY_TAKE: n_device_claim_op = 12;
pub const N_DEVICE_CLAIM_DMA_CREATE: n_device_claim_op = 13;
pub const N_DEVICE_CLAIM_DMA_ADDRESSES: n_device_claim_op = 14;
pub const N_DEVICE_CLAIM_PEER_OFFER: n_device_claim_op = 15;
pub const N_DEVICE_CLAIM_PEER_WITHDRAW: n_device_claim_op = 16;
pub const N_DEVICE_CLAIM_PEER_MAP: n_device_claim_op = 17;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_claim_info {
    pub start: u64,
    pub reach: u64,
    pub dma_bits: u64,
    pub device: n_frame_slice,
}
impl Default for n_device_claim_info {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_claim_info>() == 40 && ::core::mem::align_of::<n_device_claim_info>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_claim_dependents {
    pub records: n_frame_slice,
}
impl Default for n_device_claim_dependents {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_claim_dependents>() == 16 && ::core::mem::align_of::<n_device_claim_dependents>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_claim_resources {
    pub out: *mut n_device_resource,
    pub max: u64,
}
impl Default for n_device_claim_resources {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_claim_resources>() == 16 && ::core::mem::align_of::<n_device_claim_resources>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_interrupt_want {
    pub cpu: u64,
    pub numa: u64,
}
impl Default for n_device_interrupt_want {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_interrupt_want>() == 16 && ::core::mem::align_of::<n_device_interrupt_want>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_claim_interrupts {
    pub wants: *const n_device_interrupt_want,
    pub count: u64,
}
impl Default for n_device_claim_interrupts {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_claim_interrupts>() == 16 && ::core::mem::align_of::<n_device_claim_interrupts>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_claim_interrupt_take {
    pub settled: *const u64,
    pub bits: *mut u64,
    pub words: u64,
}
impl Default for n_device_claim_interrupt_take {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_claim_interrupt_take>() == 24 && ::core::mem::align_of::<n_device_claim_interrupt_take>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_claim_offer {
    pub kind: n_text,
    pub instance: u64,
    pub label: n_text,
}
impl Default for n_device_claim_offer {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_claim_offer>() == 40 && ::core::mem::align_of::<n_device_claim_offer>() == 8);
pub type n_device_note = core::ffi::c_ulong;
pub const N_DEVICE_POWER_SUSPEND: n_device_note = 1;
pub const N_DEVICE_POWER_RESUME: n_device_note = 2;
pub const N_DEVICE_FAULT_GONE: n_device_note = 3;
pub const N_DEVICE_FAULT_RECOVERABLE: n_device_note = 4;
pub const N_DEVICE_FAULT_FATAL: n_device_note = 5;
pub type n_device_power_to = core::ffi::c_ulong;
pub const N_DEVICE_POWER_TO_SLEEP: n_device_power_to = 1;
pub const N_DEVICE_POWER_TO_IMAGE: n_device_power_to = 2;
pub const N_DEVICE_POWER_TO_OFF: n_device_power_to = 3;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_power_note {
    pub event: u64,
    pub to: u64,
}
impl Default for n_device_power_note {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_power_note>() == 16 && ::core::mem::align_of::<n_device_power_note>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_claim_dma_create {
    pub bytes: u64,
    pub bits: u64,
    pub flags: u64,
    pub numa: u64,
}
impl Default for n_device_claim_dma_create {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_claim_dma_create>() == 32 && ::core::mem::align_of::<n_device_claim_dma_create>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_claim_dma_addresses {
    pub section: n_handle,
    pub first: u64,
    pub out: *mut u64,
    pub count: u64,
}
impl Default for n_device_claim_dma_addresses {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_claim_dma_addresses>() == 32 && ::core::mem::align_of::<n_device_claim_dma_addresses>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_claim_peer_offer {
    pub slot: u64,
    pub offset: u64,
    pub bytes: u64,
    pub access: u64,
}
impl Default for n_device_claim_peer_offer {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_claim_peer_offer>() == 32 && ::core::mem::align_of::<n_device_claim_peer_offer>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_claim_peer_map {
    pub peer: u64,
    pub slot: u64,
    pub offset: u64,
    pub bytes: u64,
    pub access: u64,
    pub device: u64,
}
impl Default for n_device_claim_peer_map {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_claim_peer_map>() == 48 && ::core::mem::align_of::<n_device_claim_peer_map>() == 8);
pub type n_acpi_type = core::ffi::c_ulong;
pub const N_ACPI_NONE: n_acpi_type = 0;
pub const N_ACPI_INTEGER: n_acpi_type = 1;
pub const N_ACPI_STRING: n_acpi_type = 2;
pub const N_ACPI_BUFFER: n_acpi_type = 3;
pub const N_ACPI_PACKAGE: n_acpi_type = 4;
pub const N_ACPI_REFERENCE: n_acpi_type = 5;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_acpi_value {
    pub type_: u64,
    pub length: u64,
    pub value: u64,
}
impl Default for n_acpi_value {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_acpi_value>() == 24 && ::core::mem::align_of::<n_acpi_value>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_claim_acpi_eval {
    pub node: u64,
    pub nargs: u64,
    pub name: [core::ffi::c_char; 4],
    pub args: *const n_acpi_value,
    pub data: *const u8,
    pub data_size: u64,
    pub out: *mut u8,
    pub out_size: u64,
}
impl Default for n_device_claim_acpi_eval {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_claim_acpi_eval>() == 64 && ::core::mem::align_of::<n_device_claim_acpi_eval>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_device_claim_acpi_notify_take {
    pub values: *mut u64,
    pub max: u64,
    pub lost: u64,
}
impl Default for n_device_claim_acpi_notify_take {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_device_claim_acpi_notify_take>() == 24 && ::core::mem::align_of::<n_device_claim_acpi_notify_take>() == 8);
#[repr(C)]
#[derive(Debug)]
pub struct n_device_list {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_pci_bar {
    pub address: u64,
    pub size: u64,
    pub flags: u64,
}
impl Default for n_pci_bar {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_pci_bar>() == 24 && ::core::mem::align_of::<n_pci_bar>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_pci_info {
    pub bytes: u64,
    pub target: u64,
    pub vendor: u64,
    pub device: u64,
    pub subsystem_vendor: u64,
    pub subsystem_id: u64,
    pub cls: u64,
    pub subcls: u64,
    pub progif: u64,
    pub revision: u64,
    pub msi_vectors: u64,
    pub msix_vectors: u64,
    pub upstream: u64,
    pub flags: u64,
    pub link_speed: u64,
    pub link_width: u64,
    pub link_speed_max: u64,
    pub link_width_max: u64,
    pub bar: [n_pci_bar; 6],
}
impl Default for n_pci_info {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_pci_info>() == 288 && ::core::mem::align_of::<n_pci_info>() == 8);
pub type n_usb_speed = core::ffi::c_ulong;
pub const N_USB_LOW: n_usb_speed = 0;
pub const N_USB_FULL: n_usb_speed = 1;
pub const N_USB_HIGH: n_usb_speed = 2;
pub const N_USB_GEN1X1: n_usb_speed = 3;
pub const N_USB_GEN1X2: n_usb_speed = 4;
pub const N_USB_GEN2X1: n_usb_speed = 5;
pub const N_USB_GEN2X2: n_usb_speed = 6;
pub type n_usb_endpoint_type = core::ffi::c_ulong;
pub const N_USB_CONTROL: n_usb_endpoint_type = 0;
pub const N_USB_ISOCHRONOUS: n_usb_endpoint_type = 1;
pub const N_USB_BULK: n_usb_endpoint_type = 2;
pub const N_USB_INTERRUPT: n_usb_endpoint_type = 3;
pub type n_usb_status = core::ffi::c_ulong;
pub const N_USB_DONE: n_usb_status = 0;
pub const N_USB_STALL: n_usb_status = 1;
pub const N_USB_ERROR: n_usb_status = 2;
pub const N_USB_CANCELLED: n_usb_status = 3;
pub const N_USB_GONE: n_usb_status = 4;
pub const N_USB_TIMEOUT: n_usb_status = 5;
pub const N_USB_MISSED: n_usb_status = 6;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_usb_setup {
    pub type_: u8,
    pub request: u8,
    pub value: u16,
    pub index: u16,
    pub length: u16,
}
impl Default for n_usb_setup {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_usb_setup>() == 8 && ::core::mem::align_of::<n_usb_setup>() == 2);
pub type n_usb_call = core::ffi::c_ulong;
pub const N_USB_CALL_INFO: n_usb_call = 1;
pub const N_USB_CALL_CONTROL: n_usb_call = 2;
pub const N_USB_CALL_TRANSFER: n_usb_call = 3;
pub const N_USB_CALL_CLEAR_HALT: n_usb_call = 4;
pub const N_USB_CALL_ALTERNATE: n_usb_call = 5;
pub const N_USB_CALL_ISOCHRONOUS: n_usb_call = 6;
pub const N_USB_CALL_ABORT: n_usb_call = 7;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_usb_info {
    pub speed: u64,
    pub interface: u64,
    pub alternate: u64,
    pub depth: u64,
    pub device_bytes: u64,
    pub configuration_bytes: u64,
}
impl Default for n_usb_info {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_usb_info>() == 48 && ::core::mem::align_of::<n_usb_info>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_usb_packet {
    pub status: u64,
    pub actual: u64,
}
impl Default for n_usb_packet {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_usb_packet>() == 16 && ::core::mem::align_of::<n_usb_packet>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_usb_transfer {
    pub setup: n_usb_setup,
    pub endpoint: u64,
    pub data: *mut core::ffi::c_void,
    pub length: u64,
    pub packets: u64,
    pub lengths: *const u64,
    pub results: *mut n_usb_packet,
    pub deadline: u64,
    pub frame: u64,
}
impl Default for n_usb_transfer {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_usb_transfer>() == 72 && ::core::mem::align_of::<n_usb_transfer>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_usb_result {
    pub status: u64,
    pub actual: u64,
}
impl Default for n_usb_result {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_usb_result>() == 16 && ::core::mem::align_of::<n_usb_result>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_language_text {
    pub language: n_text,
    pub text: n_text,
}
impl Default for n_language_text {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_language_text>() == 32 && ::core::mem::align_of::<n_language_text>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_language {
    pub language: n_text,
    pub region: n_text,
    pub date_order: n_text,
    pub clock: n_text,
    pub number: n_text,
}
impl Default for n_language {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_language>() == 80 && ::core::mem::align_of::<n_language>() == 8);
pub type n_setting_kind = core::ffi::c_ulong;
pub const N_SETTING_BOOL: n_setting_kind = 1;
pub const N_SETTING_INTEGER: n_setting_kind = 2;
pub const N_SETTING_CHOICE: n_setting_kind = 3;
pub const N_SETTING_TEXT: n_setting_kind = 4;
pub const N_SETTING_RECORD: n_setting_kind = 5;
pub type n_setting_scope = core::ffi::c_ulong;
pub const N_SETTING_MACHINE: n_setting_scope = 1;
pub const N_SETTING_USER: n_setting_scope = 2;
pub const N_SETTING_DEVICE: n_setting_scope = 3;
pub const N_SETTING_USER_DEVICE: n_setting_scope = 4;
pub type n_setting_how = core::ffi::c_ulong;
pub const N_SETTING_SAVE: n_setting_how = 1;
pub const N_SETTING_TRY: n_setting_how = 2;
pub const N_SETTING_PREVIEW: n_setting_how = 3;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_setting_value {
    pub automatic: u64,
    pub number: i64,
    pub text: n_text,
}
impl Default for n_setting_value {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_setting_value>() == 32 && ::core::mem::align_of::<n_setting_value>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_setting {
    pub name: n_text,
    pub device: n_text,
    pub serial: u64,
    pub flags: u64,
    pub value: n_setting_value,
}
impl Default for n_setting {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_setting>() == 80 && ::core::mem::align_of::<n_setting>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_setting_option {
    pub name: n_text,
    pub names: *const n_language_text,
    pub names_count: u64,
}
impl Default for n_setting_option {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_setting_option>() == 32 && ::core::mem::align_of::<n_setting_option>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_setting_decl {
    pub name: n_text,
    pub kind: u64,
    pub scope: u64,
    pub flags: u64,
    pub low: i64,
    pub high: i64,
    pub step: i64,
    pub values: *const i64,
    pub values_count: u64,
    pub options: *const n_setting_option,
    pub options_count: u64,
    pub unit: n_text,
    pub form: n_text,
    pub schema: n_schema,
    pub fallback: n_setting_value,
    pub names: *const n_language_text,
    pub names_count: u64,
    pub abouts: *const n_language_text,
    pub abouts_count: u64,
}
impl Default for n_setting_decl {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_setting_decl>() == 208 && ::core::mem::align_of::<n_setting_decl>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_setting_change {
    pub bytes: u64,
    pub name: n_text,
    pub device: n_text,
    pub value: n_setting_value,
    pub how: u64,
    pub until: u64,
    pub if_serial: u64,
}
impl Default for n_setting_change {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_setting_change>() == 96 && ::core::mem::align_of::<n_setting_change>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_setting_apply {
    pub tag: u64,
    pub name: n_text,
    pub device: n_text,
    pub value: n_setting_value,
}
impl Default for n_setting_apply {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_setting_apply>() == 72 && ::core::mem::align_of::<n_setting_apply>() == 8);
#[repr(C)]
#[derive(Debug)]
pub struct n_setting_owner {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_fenv {
    pub state: u64,
}
impl Default for n_fenv {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_fenv>() == 8 && ::core::mem::align_of::<n_fenv>() == 8);
pub type fenv_t = n_fenv;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_femode {
    pub state: u64,
}
impl Default for n_femode {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_femode>() == 8 && ::core::mem::align_of::<n_femode>() == 8);
pub type femode_t = n_femode;
pub type fexcept_t = u64;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct imaxdiv_t {
    pub quot: intmax_t,
    pub rem: intmax_t,
}
impl Default for imaxdiv_t {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<imaxdiv_t>() == 16 && ::core::mem::align_of::<imaxdiv_t>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct lconv {
    pub decimal_point: *mut core::ffi::c_char,
    pub thousands_sep: *mut core::ffi::c_char,
    pub grouping: *mut core::ffi::c_char,
    pub mon_decimal_point: *mut core::ffi::c_char,
    pub mon_thousands_sep: *mut core::ffi::c_char,
    pub mon_grouping: *mut core::ffi::c_char,
    pub positive_sign: *mut core::ffi::c_char,
    pub negative_sign: *mut core::ffi::c_char,
    pub currency_symbol: *mut core::ffi::c_char,
    pub frac_digits: core::ffi::c_char,
    pub p_cs_precedes: core::ffi::c_char,
    pub n_cs_precedes: core::ffi::c_char,
    pub p_sep_by_space: core::ffi::c_char,
    pub n_sep_by_space: core::ffi::c_char,
    pub p_sign_posn: core::ffi::c_char,
    pub n_sign_posn: core::ffi::c_char,
    pub int_curr_symbol: *mut core::ffi::c_char,
    pub int_frac_digits: core::ffi::c_char,
    pub int_p_cs_precedes: core::ffi::c_char,
    pub int_n_cs_precedes: core::ffi::c_char,
    pub int_p_sep_by_space: core::ffi::c_char,
    pub int_n_sep_by_space: core::ffi::c_char,
    pub int_p_sign_posn: core::ffi::c_char,
    pub int_n_sign_posn: core::ffi::c_char,
}
impl Default for lconv {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<lconv>() == 96 && ::core::mem::align_of::<lconv>() == 8);
pub type float_t = f32;
pub type double_t = f64;
#[repr(C, align(16))]
#[derive(Debug, Copy, Clone)]
pub struct n_jump {
    pub words: [u64; 32],
}
impl Default for n_jump {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_jump>() == 256 && ::core::mem::align_of::<n_jump>() == 16);
pub type jmp_buf = [n_jump; 1];
pub type va_list = __builtin_va_list;
#[repr(C)]
#[derive(Debug)]
pub struct n_stream {
    _unused: [u8; 0],
}
pub type FILE = n_stream;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_stream_position {
    pub at: u64,
}
impl Default for n_stream_position {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_stream_position>() == 8 && ::core::mem::align_of::<n_stream_position>() == 8);
pub type fpos_t = n_stream_position;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct div_t {
    pub quot: core::ffi::c_int,
    pub rem: core::ffi::c_int,
}
impl Default for div_t {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<div_t>() == 16 && ::core::mem::align_of::<div_t>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct ldiv_t {
    pub quot: core::ffi::c_long,
    pub rem: core::ffi::c_long,
}
impl Default for ldiv_t {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<ldiv_t>() == 16 && ::core::mem::align_of::<ldiv_t>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct lldiv_t {
    pub quot: core::ffi::c_longlong,
    pub rem: core::ffi::c_longlong,
}
impl Default for lldiv_t {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<lldiv_t>() == 16 && ::core::mem::align_of::<lldiv_t>() == 8);
#[repr(C)]
#[derive(Debug)]
pub struct n_c_thread {
    _unused: [u8; 0],
}
pub type thrd_t = *mut n_c_thread;
pub type thrd_start_t = ::core::option::Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> core::ffi::c_int>;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_c_mutex {
    pub state: u64,
    pub kind: u64,
    pub owner: u64,
    pub depth: u64,
}
impl Default for n_c_mutex {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_c_mutex>() == 32 && ::core::mem::align_of::<n_c_mutex>() == 8);
pub type mtx_t = n_c_mutex;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_c_condition {
    pub sequence: u64,
    pub waiters: u64,
}
impl Default for n_c_condition {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_c_condition>() == 16 && ::core::mem::align_of::<n_c_condition>() == 8);
pub type cnd_t = n_c_condition;
pub type tss_t = u64;
pub type tss_dtor_t = ::core::option::Option<unsafe extern "C" fn(*mut core::ffi::c_void)>;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct timespec {
    pub tv_sec: time_t,
    pub tv_nsec: core::ffi::c_long,
}
impl Default for timespec {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<timespec>() == 16 && ::core::mem::align_of::<timespec>() == 8);
pub type clock_t = i64;
pub type time_t = i64;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct tm {
    pub tm_sec: core::ffi::c_int,
    pub tm_min: core::ffi::c_int,
    pub tm_hour: core::ffi::c_int,
    pub tm_mday: core::ffi::c_int,
    pub tm_mon: core::ffi::c_int,
    pub tm_year: core::ffi::c_int,
    pub tm_wday: core::ffi::c_int,
    pub tm_yday: core::ffi::c_int,
    pub tm_isdst: core::ffi::c_int,
}
impl Default for tm {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<tm>() == 72 && ::core::mem::align_of::<tm>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_mbstate {
    pub words: [u64; 2],
}
impl Default for n_mbstate {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_mbstate>() == 16 && ::core::mem::align_of::<n_mbstate>() == 8);
pub type mbstate_t = n_mbstate;
pub type char8_t = core::ffi::c_uchar;
pub type char16_t = uint_least16_t;
pub type char32_t = uint_least32_t;
pub type wint_t = core::ffi::c_uint;
pub type wctrans_t = u64;
pub type wctype_t = u64;
pub const N_DEVICE_LEDGER_OPEN_SCHEMA: n_schema = n_schema { lo: 0x43de35401307fee4, hi: 0xb2fa99087eb6bd40 };
pub const N_DEVICE_LEDGER_INTERRUPTS_SCHEMA: n_schema = n_schema { lo: 0x1bd87df03b912e21, hi: 0xb0bdaa9431117db2 };
pub const N_DEVICE_CLAIM_INFO_SCHEMA: n_schema = n_schema { lo: 0x06a781140c80b5f9, hi: 0x8648f503786cc2c9 };
pub const N_DEVICE_CLAIM_DEPENDENTS_SCHEMA: n_schema = n_schema { lo: 0xdf52d7b707dc00fa, hi: 0x29ff65f3565f6754 };
pub const N_CREATED_SCHEMA: n_schema = n_schema { lo: 0x61e3cb88c033b93c, hi: 0x865db73f79bec81b };
pub const N_TYPE_SCHEMA: n_schema = n_schema { lo: 0xd599ffae4b0248b1, hi: 0xa7782709a27e9d15 };
pub const N_LINK_FAILURE_SCHEMA: n_schema = n_schema { lo: 0x52457a6deea4097e, hi: 0x1f6c77566b627ea6 };
pub const N_JOB_CREATE_SCHEMA: n_schema = n_schema { lo: 0x62dddcd2776b2900, hi: 0x122b93867d3863ba };
pub const N_JOB_USAGE_SCHEMA: n_schema = n_schema { lo: 0xeaf91f7f2de2f7a0, hi: 0x18278af5aa54c311 };
pub const N_JOB_FAULTS_SCHEMA: n_schema = n_schema { lo: 0x131205f156e8e25e, hi: 0x0efd574e9b2f6c4d };
pub const N_JOB_PROCESSES_SCHEMA: n_schema = n_schema { lo: 0xd387e861ce4faa26, hi: 0xaee20233f7d45841 };
pub const N_JOB_CPUS_SCHEMA: n_schema = n_schema { lo: 0xf19b08efca95e534, hi: 0x0a28c0049ff1a944 };
pub const N_SECTION_CREATE_SCHEMA: n_schema = n_schema { lo: 0x47289bd96e125701, hi: 0x116385c27e30ddf5 };
pub const N_SECTION_INFO_SCHEMA: n_schema = n_schema { lo: 0xb026382af9e190b9, hi: 0x81fabf380f9e7c1b };
pub const N_PAGER_CREATE_SCHEMA: n_schema = n_schema { lo: 0x3a5536d555dad9a0, hi: 0x13d0ab690728eb67 };
pub const N_SANDBOX_CREATE_SCHEMA: n_schema = n_schema { lo: 0xe21fad9850bad4c7, hi: 0x51aee32e12161db0 };
pub const N_POWER_STATE_SCHEMA: n_schema = n_schema { lo: 0xdaf70ad04e4d67d4, hi: 0xa40dbf4cf10f5023 };
pub const N_POWER_EVENTS_SCHEMA: n_schema = n_schema { lo: 0xd0543f1a9877c909, hi: 0x31263b2c6c581f1b };
pub const N_PROCESS_END_SCHEMA: n_schema = n_schema { lo: 0xcadb86a2c8e89f51, hi: 0xe71b81dd9d16646c };
pub const N_PROCESS_USAGE_SCHEMA: n_schema = n_schema { lo: 0x91f2361e5ea13bf4, hi: 0xfa5abe8788a54e86 };
pub const N_PROCESS_INFO_SCHEMA: n_schema = n_schema { lo: 0x674532c0ad7ee396, hi: 0xf846f2ca00c603ba };
pub const N_PROCESS_IMAGES_SCHEMA: n_schema = n_schema { lo: 0x61d6512f90fa16b0, hi: 0xa57bab7175f0845a };
pub const N_THREAD_INFO_SCHEMA: n_schema = n_schema { lo: 0xe4c2799da923d59d, hi: 0x4a075f46d76fb09c };
pub const N_THREAD_STACK_SCHEMA: n_schema = n_schema { lo: 0xf8ef4718a795e089, hi: 0x563995156337585b };
pub const N_THREAD_FAULTS_SCHEMA: n_schema = n_schema { lo: 0x342de5821524f717, hi: 0xb85efadbe99b20b0 };
pub const N_PROGRAM_ACTION_SCHEMA: n_schema = n_schema { lo: 0x5983d2cdf953c9db, hi: 0x77e4d5c1f890136a };
pub const N_PROGRAM_OPEN_SCHEMA: n_schema = n_schema { lo: 0x0d92ca8ca4667fb8, hi: 0x22e016144c4aa9bd };
pub const N_COMPLETION_QUEUE_CREATE_SCHEMA: n_schema = n_schema { lo: 0xe58e397d158d57c1, hi: 0x8c1c45c4ff502fd8 };
pub const N_IO_RING_CREATE_SCHEMA: n_schema = n_schema { lo: 0xc907d8b7d5ec5db2, hi: 0x273f52f26734c90b };
pub const N_TIMER_CREATE_SCHEMA: n_schema = n_schema { lo: 0x5c7cbb2fe219e540, hi: 0xf873712e170803c0 };
pub const N_SERVICE_RESULT_SCHEMA: n_schema = n_schema { lo: 0x7920a3804db04486, hi: 0xa0a18bbb440021b2 };
pub const N_SERVICE_QUERY_SCHEMA: n_schema = n_schema { lo: 0xbc604964c3add37f, hi: 0xa87784b32abfb203 };
pub const N_SERVICE_WATCH_SCHEMA: n_schema = n_schema { lo: 0x2c5ce7aeeaf007c6, hi: 0xf97b3620af00a0c8 };
pub const N_SERVICE_START_SCHEMA: n_schema = n_schema { lo: 0x05f384109bc0dc95, hi: 0xca14c05cde101ed4 };
pub const N_SERVICE_REQUEST_SCHEMA: n_schema = n_schema { lo: 0xe01a463e69be41bb, hi: 0x659f6df979b70315 };
pub const N_SERVICE_READY_SCHEMA: n_schema = n_schema { lo: 0x35a464c0ec154607, hi: 0xc26205c8952d9999 };
pub const N_SERVICE_SESSION_SCHEMA: n_schema = n_schema { lo: 0x986b2df0f47fd3de, hi: 0xb36bc8a938f4c2da };
pub const N_SERVICE_HANDLE_SCHEMA: n_schema = n_schema { lo: 0xfcf41cb7c237163b, hi: 0x9cccc8f36528ea19 };
pub const N_STORE_OPEN_SCHEMA: n_schema = n_schema { lo: 0x857fe3e152e66b4d, hi: 0x388e27aaabbd7120 };
pub const N_STORE_INFO_SCHEMA: n_schema = n_schema { lo: 0x845b1c331f66ec7a, hi: 0x0707cd6685aaba21 };
pub const N_STORE_PATH_SCHEMA: n_schema = n_schema { lo: 0x539408a6a632be02, hi: 0xab4c7deba2ca7aa4 };
pub const N_STORE_VOLUME_SCHEMA: n_schema = n_schema { lo: 0xfc05ac3aca0e1934, hi: 0x4183984931c0acfe };
pub const N_STORE_LIST_SCHEMA: n_schema = n_schema { lo: 0x291661bc835c71df, hi: 0x1e8f64c88f29957e };
#[link(name = "core")]
unsafe extern "C" {
    pub fn n_result_text(code: n_result, text: *mut u8, cap: u64) -> n_result;
    pub fn n_frame_head(schema: n_schema, payload_bytes: u64, handle_count: u64) -> n_frame;
    pub fn n_frame_is(frame: *const n_frame, schema: n_schema) -> bool;
    pub fn n_frame_fits(frame: *const n_frame, bytes: u64) -> bool;
    pub fn n_frame_payload(frame: *const n_frame) -> *const core::ffi::c_void;
    pub fn n_frame_handles(frame: *const n_frame) -> *const n_handle;
    pub fn n_frame_slice_fits(frame: *const n_frame, slice: n_frame_slice, element_bytes: u64) -> bool;
    pub fn n_frame_text(frame: *const n_frame, slice: n_frame_slice) -> n_text;
    pub fn n_frame_build_begin(b: *mut n_frame_build, fixed_bytes: u64, extra_bytes: u64) -> *mut core::ffi::c_void;
    pub fn n_frame_build_bytes(b: *mut n_frame_build, data: *const core::ffi::c_void, bytes: u64, count: u64) -> n_frame_slice;
    pub fn n_frame_build_text(b: *mut n_frame_build, text: n_text) -> n_frame_slice;
    pub fn n_frame_build_room(b: *mut n_frame_build, bytes: u64, count: u64, slice: *mut n_frame_slice) -> *mut core::ffi::c_void;
    pub fn n_frame_build_end(b: *mut n_frame_build, schema: n_schema, handles: *const n_handle, handle_count: u64, out: *mut *mut n_frame, bytes: *mut u64) -> n_result;
    pub fn n_frame_close(frame: *const n_frame, bytes: u64);
    pub fn n_frame_array(frame: *const n_frame, slice: n_frame_slice, element_bytes: u64) -> *const core::ffi::c_void;
    pub fn n_pack_bound(payload_bytes: u64) -> u64;
    pub fn n_pack_begin(pack: *mut n_pack, element_bytes: u64, count: u64, extra_bytes: u64) -> n_result;
    pub fn n_pack_put(pack: *mut n_pack, i: u64, record: *const core::ffi::c_void, bytes: u64);
    pub fn n_pack_take(pack: *mut n_pack, bytes: u64) -> *mut core::ffi::c_void;
    pub fn n_pack_text(pack: *mut n_pack, text: n_text, out: *mut n_text) -> bool;
    pub fn n_pack_frame_text(pack: *mut n_pack, frame: *const n_frame, slice: n_frame_slice, out: *mut n_text) -> bool;
    pub fn n_handle_close(h: n_handle) -> n_result;
    pub fn n_handle_duplicate(h: n_handle, access: u64, out: *mut n_handle) -> n_result;
    pub fn n_handle_query(h: n_handle, name: n_text, buffer: *mut n_frame, bytes: u64) -> n_result;
    pub fn n_handle_watch(h: n_handle, events: u64, cq: n_handle, key: u64) -> n_result;
    pub fn n_handle_open(parent: n_handle, name: n_text, access: u64, frames: *const n_frames, out: *mut n_handle) -> n_result;
    pub fn n_object_create(type_: n_text, job: n_handle, frames: *const n_frames, out: *mut n_handle) -> n_result;
    pub fn n_handle_call(h: n_handle, op: u64, args: *mut core::ffi::c_void, bytes: u64) -> n_result;
    pub fn n_library_load(space: n_handle, file: n_handle, failure: *mut n_frame, failure_bytes: u64, out: *mut *const n_image) -> n_result;
    pub fn n_image_attach(image: *const n_image) -> n_result;
    pub fn n_image_symbol(image: *const n_image, name: n_text, shape: *const u8, shape_bytes: u64, address: *mut *mut core::ffi::c_void) -> n_result;
    pub fn n_image_prepare(ranges: *const n_range, count: u64) -> n_result;
    pub fn n_image_release(ranges: *const n_range, count: u64) -> n_result;
    pub fn n_process_startup() -> *const n_startup_frame;
    pub fn n_process_launch(launch: *const n_launch, process: *mut n_handle) -> n_result;
    pub fn n_destructor_record(entry: *const u64);
    pub fn n_process_exit(code: i64) -> !;
    pub fn n_process_exit_now(code: i64) -> !;
    pub fn n_log(text: n_text) -> n_result;
    pub fn n_thread_create(job: n_handle, entry: ::core::option::Option<n_thread_entry>, context: *mut core::ffi::c_void, stack_bytes: u64, thread: *mut n_handle) -> n_result;
    pub fn n_thread_exit() -> !;
    pub fn n_thread_self() -> n_handle;
    pub fn n_cpu_index() -> u64;
    pub fn n_random(buffer: *mut u8, bytes: u64) -> n_result;
    pub fn n_cq_wait(cq: n_handle, out: *mut n_completion, max: u64, min: u64, deadline: u64) -> n_result;
    pub fn n_io_enter(ring: n_handle, submit: u64, min_complete: u64, deadline: u64) -> n_result;
    pub fn n_io_call(sqe: *const n_io_sqe, info: *mut u64) -> n_result;
    pub fn n_wait_on_address(address: *const u64, expected: u64, deadline: u64) -> n_result;
    pub fn n_wake_address(address: *const u64, count: u64) -> n_result;
    pub fn n_memory_reserve(space: n_handle, bytes: u64, align: u64, limit: u64, access: u64, flags: u64, out: *mut *mut core::ffi::c_void) -> n_result;
    pub fn n_memory_commit(space: n_handle, address: *mut core::ffi::c_void, bytes: u64, access: u64) -> n_result;
    pub fn n_memory_decommit(space: n_handle, address: *mut core::ffi::c_void, bytes: u64) -> n_result;
    pub fn n_memory_protect(space: n_handle, address: *mut core::ffi::c_void, bytes: u64, access: u64) -> n_result;
    pub fn n_memory_written(space: n_handle, address: *mut core::ffi::c_void, bytes: u64, bits: *mut u64, flags: u64) -> n_result;
    pub fn n_memory_release(space: n_handle, address: *mut core::ffi::c_void, bytes: u64) -> n_result;
    pub fn n_memory_address_end() -> u64;
    pub fn n_memory_page_bytes() -> u64;
    pub fn n_section_map(section: n_handle, space: n_handle, offset: u64, bytes: u64, access: u64, address: *mut *mut core::ffi::c_void) -> n_result;
    pub fn n_code_install(sandbox: n_handle, install: *const n_code_install) -> n_result;
    pub fn n_job_terminate(job: n_handle) -> n_result;
    pub fn n_alloc(bytes: u64, align: u64, out: *mut *mut core::ffi::c_void) -> n_result;
    pub fn n_realloc(block: *mut *mut core::ffi::c_void, bytes: u64, align: u64) -> n_result;
    pub fn n_free(block: *mut core::ffi::c_void);
    pub fn n_clock_monotonic() -> u64;
    pub fn n_clock_boot() -> u64;
    pub fn n_clock_wall() -> i64;
    pub fn n_clock_after(ns: u64) -> u64;
    pub fn n_clock_counter_hz() -> u64;
    pub fn n_clock_machine_offset(zone: *mut i64) -> i64;
    pub fn n_clock_changes() -> *const u64;
    pub fn n_sleep_until(deadline: u64);
    pub fn n_time_zone_user() -> *const n_time_zone;
    pub fn n_time_zone_find(name: n_text) -> *const n_time_zone;
    pub fn n_time_zone_name_at(index: u64) -> n_text;
    pub fn n_time_zone_name(zone: *const n_time_zone) -> n_text;
    pub fn n_time_zone_offset(zone: *const n_time_zone, utc_seconds: i64, out: *mut n_time_zone_offset);
    pub fn n_time_zone_instants(zone: *const n_time_zone, local_seconds: i64, out: *mut i64) -> u64;
    pub fn n_time_zone_transition_after(zone: *const n_time_zone, utc_seconds: i64) -> i64;
    pub fn n_time_zone_listed(index: u64) -> *const n_time_zone;
    pub fn n_time_zone_country_at(zone: *const n_time_zone, index: u64) -> n_text;
    pub fn n_path_to_url(path: n_text, url: *mut u8, cap: u64) -> n_result;
    pub fn n_path_from_url(url: n_text, path: *mut u8, cap: u64) -> n_result;
    pub fn n_channel_create(job: n_handle, a: *mut n_handle, b: *mut n_handle) -> n_result;
    pub fn n_channel_send(channel: n_handle, frame: *const n_frame, bytes: u64) -> n_result;
    pub fn n_channel_receive(channel: n_handle, buffer: *mut n_frame, bytes: u64, flags: u64) -> n_result;
    pub fn n_channel_take(channel: n_handle, wait: bool, first: *mut n_frame, buffer: *mut *mut n_frame, capacity: *mut u64) -> n_result;
    pub fn n_atomic_load(bytes: u64, object: *const core::ffi::c_void, out: *mut core::ffi::c_void);
    pub fn n_atomic_store(bytes: u64, object: *mut core::ffi::c_void, value: *const core::ffi::c_void);
    pub fn n_atomic_exchange(bytes: u64, object: *mut core::ffi::c_void, value: *const core::ffi::c_void, out: *mut core::ffi::c_void);
    pub fn n_atomic_compare_exchange(bytes: u64, object: *mut core::ffi::c_void, expected: *mut core::ffi::c_void, desired: *const core::ffi::c_void) -> bool;
    pub fn n_stack_prepare(point: *mut n_stack_point, stack_top: *mut core::ffi::c_void, shadow: u64, entry: ::core::option::Option<n_stack_entry>, context: *mut core::ffi::c_void) -> n_result;
    pub fn n_stack_switch(from: *mut n_stack_point, to: *const n_stack_point);
    pub fn n_stack_trace(addresses: *mut u64, count: u64) -> u64;
    pub fn n_parallel_run(run: *const n_parallel_run) -> n_result;
    pub fn n_parallel_count(units: u64);
    pub fn n_parallel_worker() -> u64;
    pub fn n_parallel_helpers() -> u64;
    pub fn n_unwind_raise(exception: *mut n_unwind_exception);
    pub fn n_unwind_resume(exception: *mut n_unwind_exception) -> !;
    pub fn n_unwind_discard(exception: *mut n_unwind_exception);
    pub fn n_service_connect(job: n_handle, volume_id: u64, node_id: u64, name: n_text, channel: *mut n_handle) -> n_result;
    pub fn n_service_connect_system(name: n_text, channel: *mut n_handle) -> n_result;
    pub fn n_service_call(channel: n_handle, system: n_text, request: *mut n_frame, bytes: u64, reply: *mut n_frame, reply_bytes: u64, answer: *mut *mut n_frame) -> n_result;
    pub fn n_service_build_call(b: *mut n_frame_build, schema: n_schema, handles: *const n_handle, handle_count: u64, channel: n_handle, system: n_text, reply: *mut n_frame, reply_bytes: u64, answer: *mut *mut n_frame) -> n_result;
    pub fn n_service_build_result(b: *mut n_frame_build, schema: n_schema, handles: *const n_handle, handle_count: u64, channel: n_handle, system: n_text) -> n_result;
    pub fn n_service_build_send(b: *mut n_frame_build, schema: n_schema, handles: *const n_handle, handle_count: u64, channel: n_handle) -> n_result;
    pub fn n_service_query_call(channel: n_handle, system: n_text, name: n_text, schema: n_schema, fixed_bytes: u64, reply: *mut n_frame, reply_bytes: u64, answer: *mut *mut n_frame) -> n_result;
    pub fn n_service_answer_free(answer: *mut n_frame, bytes: u64, reply: *const n_frame);
    pub fn n_service_watch(channel: n_handle, name: n_text, watch: *mut n_handle) -> n_result;
    pub fn n_file_ask(kind: u64, window: u64, start: n_handle, name: n_text, access: u64, answer: *mut n_handle) -> n_result;
    pub fn n_file_take(answer: n_handle, element_bytes: u64, choices: *mut *mut n_file_choice) -> n_result;
    pub fn n_program_open(items: *const n_open_item, count: u64, window: u64, answer: *mut n_handle) -> n_result;
    pub fn n_program_open_take(answer: n_handle) -> n_result;
    pub fn n_services_query(services: n_handle, element_bytes: u64, out: *mut *mut n_service_status) -> n_result;
    pub fn n_services_control(services: n_handle, volume_id: u64, node_id: u64, name: n_text, instance: u64, action: u64, force: bool, intent: n_handle) -> n_result;
    pub fn n_accounts_query(accounts: n_handle, query: n_text, element_bytes: u64, out: *mut *mut n_account) -> n_result;
    pub fn n_accounts_create(accounts: n_handle, name: n_text, password: n_text, admin: bool, auto_login: bool, intent: n_handle, element_bytes: u64, out: *mut *mut n_account) -> n_result;
    pub fn n_accounts_set_admin(accounts: n_handle, user: u64, admin: bool, intent: n_handle) -> n_result;
    pub fn n_accounts_verify(verify: n_handle, name: n_text, password: n_text, element_bytes: u64, out: *mut *mut n_account) -> n_result;
    pub fn n_session_end(session: n_handle, intent: n_handle) -> n_result;
    pub fn n_machine_power(machine: n_handle, action: u64, force: bool, intent: n_handle) -> n_result;
    pub fn n_device_check(at: *const u8, size: u64) -> n_result;
    pub fn n_device_prop_find(device: *const n_device, name: n_text, index: u64) -> *const n_device_prop;
    pub fn n_device_number(device: *const n_device, name: n_text, value: *mut u64) -> bool;
    pub fn n_device_rules_score(device: *const n_device, rules: *const n_device_term, count: u64) -> u64;
    pub fn n_device_list_open(out: *mut *mut n_device_list) -> n_result;
    pub fn n_device_list_close(list: *mut n_device_list);
    pub fn n_device_list_update(list: *mut n_device_list, ledger: n_handle) -> n_result;
    pub fn n_device_list_generation(list: *const n_device_list) -> u64;
    pub fn n_device_list_count(list: *const n_device_list) -> u64;
    pub fn n_device_list_at(list: *const n_device_list, index: u64) -> *const n_device;
    pub fn n_device_list_find(list: *const n_device_list, id: u64) -> *const n_device;
    pub fn n_acpi_evaluate(claim: n_handle, node: u64, name: n_text, args: *const n_acpi_value, count: u64, data: *const u8, data_bytes: u64, out: *mut u8, out_bytes: u64) -> n_result;
    pub fn n_cpu_write_combining_drain();
    pub fn n_cpu_cache_write_back(address: *const u8, bytes: u64);
    pub fn n_pci_read_info(claim: n_handle, out: *mut n_pci_info) -> n_result;
    pub fn n_pci_config_read(claim: n_handle, target: u64, offset: u64, width: u64) -> n_result;
    pub fn n_pci_config_write(claim: n_handle, offset: u64, width: u64, value: u64) -> n_result;
    pub fn n_pack_language_texts(pack: *mut n_pack, frame: *const n_frame, slice: n_frame_slice, out: *mut *const n_language_text, count: *mut u64) -> bool;
    pub fn n_language_get(element_bytes: u64, out: *mut *mut n_language) -> n_result;
    pub fn n_language_choose(language: n_text, tags: *const n_text, count: u64, element_bytes: u64) -> n_result;
    pub fn n_setting_get(name: n_text, device: n_text, element_bytes: u64, out: *mut *mut n_setting) -> n_result;
    pub fn n_setting_rows(prefix: n_text, element_bytes: u64, out: *mut *mut n_setting) -> n_result;
    pub fn n_setting_changes() -> u64;
    pub fn n_setting_watch(cq: n_handle, key: u64) -> n_result;
    pub fn n_setting_declarations(settings: n_handle, element_bytes: u64, out: *mut *mut n_setting_decl) -> n_result;
    pub fn n_setting_set(settings: n_handle, change: *const n_setting_change, intent: n_handle) -> n_result;
    pub fn n_setting_end(settings: n_handle, name: n_text, device: n_text, commit: bool) -> n_result;
    pub fn n_setting_owner_open(cq: n_handle, key: u64, out: *mut *mut n_setting_owner) -> n_result;
    pub fn n_setting_owner_declare(owner: *mut n_setting_owner, items: *const n_setting_decl, count: u64, element_bytes: u64) -> n_result;
    pub fn n_setting_owner_take(owner: *mut n_setting_owner, element_bytes: u64, out: *mut *mut n_setting_apply) -> n_result;
    pub fn n_setting_owner_answer(owner: *mut n_setting_owner, tag: u64, result: n_result) -> n_result;
    pub fn n_setting_owner_set(owner: *mut n_setting_owner, change: *const n_setting_change) -> n_result;
    pub fn n_setting_owner_close(owner: *mut n_setting_owner);
    pub fn setjmp(env: *mut n_jump) -> core::ffi::c_int;
    pub fn longjmp(env: *mut n_jump, val: core::ffi::c_int) -> !;
    pub fn memcpy(s1: *mut core::ffi::c_void, s2: *const core::ffi::c_void, n: usize) -> *mut core::ffi::c_void;
    pub fn memmove(s1: *mut core::ffi::c_void, s2: *const core::ffi::c_void, n: usize) -> *mut core::ffi::c_void;
    pub fn memcmp(s1: *const core::ffi::c_void, s2: *const core::ffi::c_void, n: usize) -> core::ffi::c_int;
    pub fn memset(s: *mut core::ffi::c_void, c: core::ffi::c_int, n: usize) -> *mut core::ffi::c_void;
}
#[link(name = "c")]
unsafe extern "C" {
    pub fn n_assert_failed(expression: *const core::ffi::c_char, file: *const core::ffi::c_char, line: u64, function: *const core::ffi::c_char) -> !;
    pub fn isalnum(c: core::ffi::c_int) -> core::ffi::c_int;
    pub fn isalpha(c: core::ffi::c_int) -> core::ffi::c_int;
    pub fn isblank(c: core::ffi::c_int) -> core::ffi::c_int;
    pub fn iscntrl(c: core::ffi::c_int) -> core::ffi::c_int;
    pub fn isdigit(c: core::ffi::c_int) -> core::ffi::c_int;
    pub fn isgraph(c: core::ffi::c_int) -> core::ffi::c_int;
    pub fn islower(c: core::ffi::c_int) -> core::ffi::c_int;
    pub fn isprint(c: core::ffi::c_int) -> core::ffi::c_int;
    pub fn ispunct(c: core::ffi::c_int) -> core::ffi::c_int;
    pub fn isspace(c: core::ffi::c_int) -> core::ffi::c_int;
    pub fn isupper(c: core::ffi::c_int) -> core::ffi::c_int;
    pub fn isxdigit(c: core::ffi::c_int) -> core::ffi::c_int;
    pub fn tolower(c: core::ffi::c_int) -> core::ffi::c_int;
    pub fn toupper(c: core::ffi::c_int) -> core::ffi::c_int;
    pub fn n_errno_address() -> *mut core::ffi::c_int;
    pub static n_fenv_default: fenv_t;
    pub static n_femode_default: femode_t;
    pub fn feclearexcept(excepts: core::ffi::c_int) -> core::ffi::c_int;
    pub fn fegetexceptflag(flagp: *mut fexcept_t, excepts: core::ffi::c_int) -> core::ffi::c_int;
    pub fn feraiseexcept(excepts: core::ffi::c_int) -> core::ffi::c_int;
    pub fn fesetexcept(excepts: core::ffi::c_int) -> core::ffi::c_int;
    pub fn fesetexceptflag(flagp: *const fexcept_t, excepts: core::ffi::c_int) -> core::ffi::c_int;
    pub fn fetestexceptflag(flagp: *const fexcept_t, excepts: core::ffi::c_int) -> core::ffi::c_int;
    pub fn fetestexcept(excepts: core::ffi::c_int) -> core::ffi::c_int;
    pub fn fegetmode(modep: *mut femode_t) -> core::ffi::c_int;
    pub fn fegetround() -> core::ffi::c_int;
    pub fn fesetmode(modep: *const femode_t) -> core::ffi::c_int;
    pub fn fesetround(rnd: core::ffi::c_int) -> core::ffi::c_int;
    pub fn fegetenv(envp: *mut fenv_t) -> core::ffi::c_int;
    pub fn feholdexcept(envp: *mut fenv_t) -> core::ffi::c_int;
    pub fn fesetenv(envp: *const fenv_t) -> core::ffi::c_int;
    pub fn feupdateenv(envp: *const fenv_t) -> core::ffi::c_int;
    pub fn imaxabs(j: intmax_t) -> intmax_t;
    pub fn imaxdiv(numer: intmax_t, denom: intmax_t) -> imaxdiv_t;
    pub fn strtoimax(nptr: *const core::ffi::c_char, endptr: *mut *mut core::ffi::c_char, base: core::ffi::c_int) -> intmax_t;
    pub fn strtoumax(nptr: *const core::ffi::c_char, endptr: *mut *mut core::ffi::c_char, base: core::ffi::c_int) -> uintmax_t;
    pub fn wcstoimax(nptr: *const wchar_t, endptr: *mut *mut wchar_t, base: core::ffi::c_int) -> intmax_t;
    pub fn wcstoumax(nptr: *const wchar_t, endptr: *mut *mut wchar_t, base: core::ffi::c_int) -> uintmax_t;
    pub fn setlocale(category: core::ffi::c_int, locale: *const core::ffi::c_char) -> *mut core::ffi::c_char;
    pub fn localeconv() -> *mut lconv;
    pub fn acos(x: f64) -> f64;
    pub fn acosf(x: f32) -> f32;
    pub fn asin(x: f64) -> f64;
    pub fn asinf(x: f32) -> f32;
    pub fn atan(x: f64) -> f64;
    pub fn atanf(x: f32) -> f32;
    pub fn atan2(x: f64, y: f64) -> f64;
    pub fn atan2f(x: f32, y: f32) -> f32;
    pub fn acospi(x: f64) -> f64;
    pub fn acospif(x: f32) -> f32;
    pub fn asinpi(x: f64) -> f64;
    pub fn asinpif(x: f32) -> f32;
    pub fn atanpi(x: f64) -> f64;
    pub fn atanpif(x: f32) -> f32;
    pub fn atan2pi(x: f64, y: f64) -> f64;
    pub fn atan2pif(x: f32, y: f32) -> f32;
    pub fn cos(x: f64) -> f64;
    pub fn cosf(x: f32) -> f32;
    pub fn sin(x: f64) -> f64;
    pub fn sinf(x: f32) -> f32;
    pub fn tan(x: f64) -> f64;
    pub fn tanf(x: f32) -> f32;
    pub fn cospi(x: f64) -> f64;
    pub fn cospif(x: f32) -> f32;
    pub fn sinpi(x: f64) -> f64;
    pub fn sinpif(x: f32) -> f32;
    pub fn tanpi(x: f64) -> f64;
    pub fn tanpif(x: f32) -> f32;
    pub fn acosh(x: f64) -> f64;
    pub fn acoshf(x: f32) -> f32;
    pub fn asinh(x: f64) -> f64;
    pub fn asinhf(x: f32) -> f32;
    pub fn atanh(x: f64) -> f64;
    pub fn atanhf(x: f32) -> f32;
    pub fn cosh(x: f64) -> f64;
    pub fn coshf(x: f32) -> f32;
    pub fn sinh(x: f64) -> f64;
    pub fn sinhf(x: f32) -> f32;
    pub fn tanh(x: f64) -> f64;
    pub fn tanhf(x: f32) -> f32;
    pub fn exp(x: f64) -> f64;
    pub fn expf(x: f32) -> f32;
    pub fn exp10(x: f64) -> f64;
    pub fn exp10f(x: f32) -> f32;
    pub fn exp10m1(x: f64) -> f64;
    pub fn exp10m1f(x: f32) -> f32;
    pub fn exp2(x: f64) -> f64;
    pub fn exp2f(x: f32) -> f32;
    pub fn exp2m1(x: f64) -> f64;
    pub fn exp2m1f(x: f32) -> f32;
    pub fn expm1(x: f64) -> f64;
    pub fn expm1f(x: f32) -> f32;
    pub fn log(x: f64) -> f64;
    pub fn logf(x: f32) -> f32;
    pub fn log10(x: f64) -> f64;
    pub fn log10f(x: f32) -> f32;
    pub fn log10p1(x: f64) -> f64;
    pub fn log10p1f(x: f32) -> f32;
    pub fn log1p(x: f64) -> f64;
    pub fn log1pf(x: f32) -> f32;
    pub fn logp1(x: f64) -> f64;
    pub fn logp1f(x: f32) -> f32;
    pub fn log2(x: f64) -> f64;
    pub fn log2f(x: f32) -> f32;
    pub fn log2p1(x: f64) -> f64;
    pub fn log2p1f(x: f32) -> f32;
    pub fn logb(x: f64) -> f64;
    pub fn logbf(x: f32) -> f32;
    pub fn frexp(x: f64, e: *mut core::ffi::c_int) -> f64;
    pub fn frexpf(x: f32, e: *mut core::ffi::c_int) -> f32;
    pub fn ilogb(x: f64) -> core::ffi::c_int;
    pub fn ilogbf(x: f32) -> core::ffi::c_int;
    pub fn llogb(x: f64) -> core::ffi::c_long;
    pub fn llogbf(x: f32) -> core::ffi::c_long;
    pub fn ldexp(x: f64, e: core::ffi::c_int) -> f64;
    pub fn ldexpf(x: f32, e: core::ffi::c_int) -> f32;
    pub fn scalbn(x: f64, n: core::ffi::c_int) -> f64;
    pub fn scalbnf(x: f32, n: core::ffi::c_int) -> f32;
    pub fn scalbln(x: f64, n: core::ffi::c_long) -> f64;
    pub fn scalblnf(x: f32, n: core::ffi::c_long) -> f32;
    pub fn modf(value: f64, iptr: *mut f64) -> f64;
    pub fn modff(value: f32, iptr: *mut f32) -> f32;
    pub fn cbrt(x: f64) -> f64;
    pub fn cbrtf(x: f32) -> f32;
    pub fn fabs(x: f64) -> f64;
    pub fn fabsf(x: f32) -> f32;
    pub fn hypot(x: f64, y: f64) -> f64;
    pub fn hypotf(x: f32, y: f32) -> f32;
    pub fn pow(x: f64, y: f64) -> f64;
    pub fn powf(x: f32, y: f32) -> f32;
    pub fn powr(x: f64, y: f64) -> f64;
    pub fn powrf(x: f32, y: f32) -> f32;
    pub fn rsqrt(x: f64) -> f64;
    pub fn rsqrtf(x: f32) -> f32;
    pub fn sqrt(x: f64) -> f64;
    pub fn sqrtf(x: f32) -> f32;
    pub fn compoundn(x: f64, n: core::ffi::c_longlong) -> f64;
    pub fn compoundnf(x: f32, n: core::ffi::c_longlong) -> f32;
    pub fn pown(x: f64, n: core::ffi::c_longlong) -> f64;
    pub fn pownf(x: f32, n: core::ffi::c_longlong) -> f32;
    pub fn rootn(x: f64, n: core::ffi::c_longlong) -> f64;
    pub fn rootnf(x: f32, n: core::ffi::c_longlong) -> f32;
    pub fn erf(x: f64) -> f64;
    pub fn erff(x: f32) -> f32;
    pub fn erfc(x: f64) -> f64;
    pub fn erfcf(x: f32) -> f32;
    pub fn lgamma(x: f64) -> f64;
    pub fn lgammaf(x: f32) -> f32;
    pub fn tgamma(x: f64) -> f64;
    pub fn tgammaf(x: f32) -> f32;
    pub fn ceil(x: f64) -> f64;
    pub fn ceilf(x: f32) -> f32;
    pub fn floor(x: f64) -> f64;
    pub fn floorf(x: f32) -> f32;
    pub fn nearbyint(x: f64) -> f64;
    pub fn nearbyintf(x: f32) -> f32;
    pub fn rint(x: f64) -> f64;
    pub fn rintf(x: f32) -> f32;
    pub fn round(x: f64) -> f64;
    pub fn roundf(x: f32) -> f32;
    pub fn roundeven(x: f64) -> f64;
    pub fn roundevenf(x: f32) -> f32;
    pub fn trunc(x: f64) -> f64;
    pub fn truncf(x: f32) -> f32;
    pub fn lrint(x: f64) -> core::ffi::c_long;
    pub fn lrintf(x: f32) -> core::ffi::c_long;
    pub fn llrint(x: f64) -> core::ffi::c_longlong;
    pub fn llrintf(x: f32) -> core::ffi::c_longlong;
    pub fn lround(x: f64) -> core::ffi::c_long;
    pub fn lroundf(x: f32) -> core::ffi::c_long;
    pub fn llround(x: f64) -> core::ffi::c_longlong;
    pub fn llroundf(x: f32) -> core::ffi::c_longlong;
    pub fn fromfp(x: f64, rnd: core::ffi::c_int, width: core::ffi::c_uint) -> f64;
    pub fn fromfpf(x: f32, rnd: core::ffi::c_int, width: core::ffi::c_uint) -> f32;
    pub fn ufromfp(x: f64, rnd: core::ffi::c_int, width: core::ffi::c_uint) -> f64;
    pub fn ufromfpf(x: f32, rnd: core::ffi::c_int, width: core::ffi::c_uint) -> f32;
    pub fn fromfpx(x: f64, rnd: core::ffi::c_int, width: core::ffi::c_uint) -> f64;
    pub fn fromfpxf(x: f32, rnd: core::ffi::c_int, width: core::ffi::c_uint) -> f32;
    pub fn ufromfpx(x: f64, rnd: core::ffi::c_int, width: core::ffi::c_uint) -> f64;
    pub fn ufromfpxf(x: f32, rnd: core::ffi::c_int, width: core::ffi::c_uint) -> f32;
    pub fn fmod(x: f64, y: f64) -> f64;
    pub fn fmodf(x: f32, y: f32) -> f32;
    pub fn remainder(x: f64, y: f64) -> f64;
    pub fn remainderf(x: f32, y: f32) -> f32;
    pub fn remquo(x: f64, y: f64, quo: *mut core::ffi::c_int) -> f64;
    pub fn remquof(x: f32, y: f32, quo: *mut core::ffi::c_int) -> f32;
    pub fn copysign(x: f64, y: f64) -> f64;
    pub fn copysignf(x: f32, y: f32) -> f32;
    pub fn nextafter(x: f64, y: f64) -> f64;
    pub fn nextafterf(x: f32, y: f32) -> f32;
    pub fn nextup(x: f64) -> f64;
    pub fn nextupf(x: f32) -> f32;
    pub fn nextdown(x: f64) -> f64;
    pub fn nextdownf(x: f32) -> f32;
    pub fn nan(tagp: *const core::ffi::c_char) -> f64;
    pub fn nanf(tagp: *const core::ffi::c_char) -> f32;
    pub fn canonicalize(cx: *mut f64, x: *const f64) -> core::ffi::c_int;
    pub fn canonicalizef(cx: *mut f32, x: *const f32) -> core::ffi::c_int;
    pub fn canonicalizel(cx: *mut u128, x: *const u128) -> core::ffi::c_int;
    pub fn getpayload(x: *const f64) -> f64;
    pub fn getpayloadf(x: *const f32) -> f32;
    pub fn setpayload(res: *mut f64, pl: f64) -> core::ffi::c_int;
    pub fn setpayloadf(res: *mut f32, pl: f32) -> core::ffi::c_int;
    pub fn setpayloadsig(res: *mut f64, pl: f64) -> core::ffi::c_int;
    pub fn setpayloadsigf(res: *mut f32, pl: f32) -> core::ffi::c_int;
    pub fn fdim(x: f64, y: f64) -> f64;
    pub fn fdimf(x: f32, y: f32) -> f32;
    pub fn fmax(x: f64, y: f64) -> f64;
    pub fn fmaxf(x: f32, y: f32) -> f32;
    pub fn fmin(x: f64, y: f64) -> f64;
    pub fn fminf(x: f32, y: f32) -> f32;
    pub fn fmaximum(x: f64, y: f64) -> f64;
    pub fn fmaximumf(x: f32, y: f32) -> f32;
    pub fn fminimum(x: f64, y: f64) -> f64;
    pub fn fminimumf(x: f32, y: f32) -> f32;
    pub fn fmaximum_mag(x: f64, y: f64) -> f64;
    pub fn fmaximum_magf(x: f32, y: f32) -> f32;
    pub fn fminimum_mag(x: f64, y: f64) -> f64;
    pub fn fminimum_magf(x: f32, y: f32) -> f32;
    pub fn fmaximum_num(x: f64, y: f64) -> f64;
    pub fn fmaximum_numf(x: f32, y: f32) -> f32;
    pub fn fminimum_num(x: f64, y: f64) -> f64;
    pub fn fminimum_numf(x: f32, y: f32) -> f32;
    pub fn fmaximum_mag_num(x: f64, y: f64) -> f64;
    pub fn fmaximum_mag_numf(x: f32, y: f32) -> f32;
    pub fn fminimum_mag_num(x: f64, y: f64) -> f64;
    pub fn fminimum_mag_numf(x: f32, y: f32) -> f32;
    pub fn fma(x: f64, y: f64, z: f64) -> f64;
    pub fn fmaf(x: f32, y: f32, z: f32) -> f32;
    pub fn fadd(x: f64, y: f64) -> f32;
    pub fn fsub(x: f64, y: f64) -> f32;
    pub fn fmul(x: f64, y: f64) -> f32;
    pub fn fdiv(x: f64, y: f64) -> f32;
    pub fn ffma(x: f64, y: f64, z: f64) -> f32;
    pub fn fsqrt(x: f64) -> f32;
    pub fn totalorder(x: *const f64, y: *const f64) -> core::ffi::c_int;
    pub fn totalorderf(x: *const f32, y: *const f32) -> core::ffi::c_int;
    pub fn totalorderl(x: *const u128, y: *const u128) -> core::ffi::c_int;
    pub fn totalordermag(x: *const f64, y: *const f64) -> core::ffi::c_int;
    pub fn totalordermagf(x: *const f32, y: *const f32) -> core::ffi::c_int;
    pub fn totalordermagl(x: *const u128, y: *const u128) -> core::ffi::c_int;
    pub fn n_fpclassify(x: f64) -> core::ffi::c_int;
    pub fn n_fpclassifyf(x: f32) -> core::ffi::c_int;
    pub fn n_iscanonical(x: f64) -> core::ffi::c_int;
    pub fn n_iscanonicalf(x: f32) -> core::ffi::c_int;
    pub fn n_issignaling(x: f64) -> core::ffi::c_int;
    pub fn n_issignalingf(x: f32) -> core::ffi::c_int;
    pub fn n_signbit(x: f64) -> core::ffi::c_int;
    pub fn n_signbitf(x: f32) -> core::ffi::c_int;
    pub fn n_iseqsig(x: f64, y: f64) -> core::ffi::c_int;
    pub fn n_iseqsigf(x: f32, y: f32) -> core::ffi::c_int;
    pub fn n_fcompare(x: f64, y: f64) -> core::ffi::c_int;
    pub fn n_fcomparef(x: f32, y: f32) -> core::ffi::c_int;
    pub fn stdc_leading_zeros_uc(value: core::ffi::c_uchar) -> core::ffi::c_uint;
    pub fn stdc_leading_zeros_us(value: core::ffi::c_ushort) -> core::ffi::c_uint;
    pub fn stdc_leading_zeros_ui(value: core::ffi::c_uint) -> core::ffi::c_uint;
    pub fn stdc_leading_zeros_ul(value: core::ffi::c_ulong) -> core::ffi::c_uint;
    pub fn stdc_leading_zeros_ull(value: core::ffi::c_ulonglong) -> core::ffi::c_uint;
    pub fn n_leading_zeros_u32(value: u32) -> core::ffi::c_uint;
    pub fn stdc_leading_ones_uc(value: core::ffi::c_uchar) -> core::ffi::c_uint;
    pub fn stdc_leading_ones_us(value: core::ffi::c_ushort) -> core::ffi::c_uint;
    pub fn stdc_leading_ones_ui(value: core::ffi::c_uint) -> core::ffi::c_uint;
    pub fn stdc_leading_ones_ul(value: core::ffi::c_ulong) -> core::ffi::c_uint;
    pub fn stdc_leading_ones_ull(value: core::ffi::c_ulonglong) -> core::ffi::c_uint;
    pub fn n_leading_ones_u32(value: u32) -> core::ffi::c_uint;
    pub fn stdc_trailing_zeros_uc(value: core::ffi::c_uchar) -> core::ffi::c_uint;
    pub fn stdc_trailing_zeros_us(value: core::ffi::c_ushort) -> core::ffi::c_uint;
    pub fn stdc_trailing_zeros_ui(value: core::ffi::c_uint) -> core::ffi::c_uint;
    pub fn stdc_trailing_zeros_ul(value: core::ffi::c_ulong) -> core::ffi::c_uint;
    pub fn stdc_trailing_zeros_ull(value: core::ffi::c_ulonglong) -> core::ffi::c_uint;
    pub fn n_trailing_zeros_u32(value: u32) -> core::ffi::c_uint;
    pub fn stdc_trailing_ones_uc(value: core::ffi::c_uchar) -> core::ffi::c_uint;
    pub fn stdc_trailing_ones_us(value: core::ffi::c_ushort) -> core::ffi::c_uint;
    pub fn stdc_trailing_ones_ui(value: core::ffi::c_uint) -> core::ffi::c_uint;
    pub fn stdc_trailing_ones_ul(value: core::ffi::c_ulong) -> core::ffi::c_uint;
    pub fn stdc_trailing_ones_ull(value: core::ffi::c_ulonglong) -> core::ffi::c_uint;
    pub fn n_trailing_ones_u32(value: u32) -> core::ffi::c_uint;
    pub fn stdc_first_leading_zero_uc(value: core::ffi::c_uchar) -> core::ffi::c_uint;
    pub fn stdc_first_leading_zero_us(value: core::ffi::c_ushort) -> core::ffi::c_uint;
    pub fn stdc_first_leading_zero_ui(value: core::ffi::c_uint) -> core::ffi::c_uint;
    pub fn stdc_first_leading_zero_ul(value: core::ffi::c_ulong) -> core::ffi::c_uint;
    pub fn stdc_first_leading_zero_ull(value: core::ffi::c_ulonglong) -> core::ffi::c_uint;
    pub fn n_first_leading_zero_u32(value: u32) -> core::ffi::c_uint;
    pub fn stdc_first_leading_one_uc(value: core::ffi::c_uchar) -> core::ffi::c_uint;
    pub fn stdc_first_leading_one_us(value: core::ffi::c_ushort) -> core::ffi::c_uint;
    pub fn stdc_first_leading_one_ui(value: core::ffi::c_uint) -> core::ffi::c_uint;
    pub fn stdc_first_leading_one_ul(value: core::ffi::c_ulong) -> core::ffi::c_uint;
    pub fn stdc_first_leading_one_ull(value: core::ffi::c_ulonglong) -> core::ffi::c_uint;
    pub fn n_first_leading_one_u32(value: u32) -> core::ffi::c_uint;
    pub fn stdc_first_trailing_zero_uc(value: core::ffi::c_uchar) -> core::ffi::c_uint;
    pub fn stdc_first_trailing_zero_us(value: core::ffi::c_ushort) -> core::ffi::c_uint;
    pub fn stdc_first_trailing_zero_ui(value: core::ffi::c_uint) -> core::ffi::c_uint;
    pub fn stdc_first_trailing_zero_ul(value: core::ffi::c_ulong) -> core::ffi::c_uint;
    pub fn stdc_first_trailing_zero_ull(value: core::ffi::c_ulonglong) -> core::ffi::c_uint;
    pub fn n_first_trailing_zero_u32(value: u32) -> core::ffi::c_uint;
    pub fn stdc_first_trailing_one_uc(value: core::ffi::c_uchar) -> core::ffi::c_uint;
    pub fn stdc_first_trailing_one_us(value: core::ffi::c_ushort) -> core::ffi::c_uint;
    pub fn stdc_first_trailing_one_ui(value: core::ffi::c_uint) -> core::ffi::c_uint;
    pub fn stdc_first_trailing_one_ul(value: core::ffi::c_ulong) -> core::ffi::c_uint;
    pub fn stdc_first_trailing_one_ull(value: core::ffi::c_ulonglong) -> core::ffi::c_uint;
    pub fn n_first_trailing_one_u32(value: u32) -> core::ffi::c_uint;
    pub fn stdc_count_zeros_uc(value: core::ffi::c_uchar) -> core::ffi::c_uint;
    pub fn stdc_count_zeros_us(value: core::ffi::c_ushort) -> core::ffi::c_uint;
    pub fn stdc_count_zeros_ui(value: core::ffi::c_uint) -> core::ffi::c_uint;
    pub fn stdc_count_zeros_ul(value: core::ffi::c_ulong) -> core::ffi::c_uint;
    pub fn stdc_count_zeros_ull(value: core::ffi::c_ulonglong) -> core::ffi::c_uint;
    pub fn n_count_zeros_u32(value: u32) -> core::ffi::c_uint;
    pub fn stdc_count_ones_uc(value: core::ffi::c_uchar) -> core::ffi::c_uint;
    pub fn stdc_count_ones_us(value: core::ffi::c_ushort) -> core::ffi::c_uint;
    pub fn stdc_count_ones_ui(value: core::ffi::c_uint) -> core::ffi::c_uint;
    pub fn stdc_count_ones_ul(value: core::ffi::c_ulong) -> core::ffi::c_uint;
    pub fn stdc_count_ones_ull(value: core::ffi::c_ulonglong) -> core::ffi::c_uint;
    pub fn n_count_ones_u32(value: u32) -> core::ffi::c_uint;
    pub fn stdc_has_single_bit_uc(value: core::ffi::c_uchar) -> bool;
    pub fn stdc_has_single_bit_us(value: core::ffi::c_ushort) -> bool;
    pub fn stdc_has_single_bit_ui(value: core::ffi::c_uint) -> bool;
    pub fn stdc_has_single_bit_ul(value: core::ffi::c_ulong) -> bool;
    pub fn stdc_has_single_bit_ull(value: core::ffi::c_ulonglong) -> bool;
    pub fn n_has_single_bit_u32(value: u32) -> bool;
    pub fn stdc_bit_width_uc(value: core::ffi::c_uchar) -> core::ffi::c_uint;
    pub fn stdc_bit_width_us(value: core::ffi::c_ushort) -> core::ffi::c_uint;
    pub fn stdc_bit_width_ui(value: core::ffi::c_uint) -> core::ffi::c_uint;
    pub fn stdc_bit_width_ul(value: core::ffi::c_ulong) -> core::ffi::c_uint;
    pub fn stdc_bit_width_ull(value: core::ffi::c_ulonglong) -> core::ffi::c_uint;
    pub fn n_bit_width_u32(value: u32) -> core::ffi::c_uint;
    pub fn stdc_bit_floor_uc(value: core::ffi::c_uchar) -> core::ffi::c_uchar;
    pub fn stdc_bit_floor_us(value: core::ffi::c_ushort) -> core::ffi::c_ushort;
    pub fn stdc_bit_floor_ui(value: core::ffi::c_uint) -> core::ffi::c_uint;
    pub fn stdc_bit_floor_ul(value: core::ffi::c_ulong) -> core::ffi::c_ulong;
    pub fn stdc_bit_floor_ull(value: core::ffi::c_ulonglong) -> core::ffi::c_ulonglong;
    pub fn n_bit_floor_u32(value: u32) -> u32;
    pub fn stdc_bit_ceil_uc(value: core::ffi::c_uchar) -> core::ffi::c_uchar;
    pub fn stdc_bit_ceil_us(value: core::ffi::c_ushort) -> core::ffi::c_ushort;
    pub fn stdc_bit_ceil_ui(value: core::ffi::c_uint) -> core::ffi::c_uint;
    pub fn stdc_bit_ceil_ul(value: core::ffi::c_ulong) -> core::ffi::c_ulong;
    pub fn stdc_bit_ceil_ull(value: core::ffi::c_ulonglong) -> core::ffi::c_ulonglong;
    pub fn n_bit_ceil_u32(value: u32) -> u32;
    pub fn n_stream_open(file: n_handle, mode: *const core::ffi::c_char, out: *mut *mut FILE) -> n_result;
    pub fn n_stream_handle(stream: *mut FILE) -> n_handle;
    pub fn n_stream_error(stream: *mut FILE) -> n_result;
    pub fn remove(filename: *const core::ffi::c_char) -> core::ffi::c_int;
    pub fn rename(old_name: *const core::ffi::c_char, new_name: *const core::ffi::c_char) -> core::ffi::c_int;
    pub fn tmpfile() -> *mut FILE;
    pub fn fclose(stream: *mut FILE) -> core::ffi::c_int;
    pub fn fflush(stream: *mut FILE) -> core::ffi::c_int;
    pub fn fopen(filename: *const core::ffi::c_char, mode: *const core::ffi::c_char) -> *mut FILE;
    pub fn freopen(filename: *const core::ffi::c_char, mode: *const core::ffi::c_char, stream: *mut FILE) -> *mut FILE;
    pub fn setbuf(stream: *mut FILE, buf: *mut core::ffi::c_char);
    pub fn setvbuf(stream: *mut FILE, buf: *mut core::ffi::c_char, mode: core::ffi::c_int, size: usize) -> core::ffi::c_int;
    pub fn fprintf(stream: *mut FILE, format: *const core::ffi::c_char, ...) -> core::ffi::c_int;
    pub fn fscanf(stream: *mut FILE, format: *const core::ffi::c_char, ...) -> core::ffi::c_int;
    pub fn snprintf(s: *mut core::ffi::c_char, n: usize, format: *const core::ffi::c_char, ...) -> core::ffi::c_int;
    pub fn sprintf(s: *mut core::ffi::c_char, format: *const core::ffi::c_char, ...) -> core::ffi::c_int;
    pub fn sscanf(s: *const core::ffi::c_char, format: *const core::ffi::c_char, ...) -> core::ffi::c_int;
    pub fn vfprintf(stream: *mut FILE, format: *const core::ffi::c_char, arg: va_list) -> core::ffi::c_int;
    pub fn vfscanf(stream: *mut FILE, format: *const core::ffi::c_char, arg: va_list) -> core::ffi::c_int;
    pub fn vsnprintf(s: *mut core::ffi::c_char, n: usize, format: *const core::ffi::c_char, arg: va_list) -> core::ffi::c_int;
    pub fn vsprintf(s: *mut core::ffi::c_char, format: *const core::ffi::c_char, arg: va_list) -> core::ffi::c_int;
    pub fn vsscanf(s: *const core::ffi::c_char, format: *const core::ffi::c_char, arg: va_list) -> core::ffi::c_int;
    pub fn fgetc(stream: *mut FILE) -> core::ffi::c_int;
    pub fn fgets(s: *mut core::ffi::c_char, n: core::ffi::c_int, stream: *mut FILE) -> *mut core::ffi::c_char;
    pub fn fputc(c: core::ffi::c_int, stream: *mut FILE) -> core::ffi::c_int;
    pub fn fputs(s: *const core::ffi::c_char, stream: *mut FILE) -> core::ffi::c_int;
    pub fn getc(stream: *mut FILE) -> core::ffi::c_int;
    pub fn putc(c: core::ffi::c_int, stream: *mut FILE) -> core::ffi::c_int;
    pub fn ungetc(c: core::ffi::c_int, stream: *mut FILE) -> core::ffi::c_int;
    pub fn fread(ptr: *mut core::ffi::c_void, size: usize, nmemb: usize, stream: *mut FILE) -> usize;
    pub fn fwrite(ptr: *const core::ffi::c_void, size: usize, nmemb: usize, stream: *mut FILE) -> usize;
    pub fn fgetpos(stream: *mut FILE, pos: *mut fpos_t) -> core::ffi::c_int;
    pub fn fseek(stream: *mut FILE, offset: core::ffi::c_long, whence: core::ffi::c_int) -> core::ffi::c_int;
    pub fn fsetpos(stream: *mut FILE, pos: *const fpos_t) -> core::ffi::c_int;
    pub fn ftell(stream: *mut FILE) -> core::ffi::c_long;
    pub fn rewind(stream: *mut FILE);
    pub fn clearerr(stream: *mut FILE);
    pub fn feof(stream: *mut FILE) -> core::ffi::c_int;
    pub fn ferror(stream: *mut FILE) -> core::ffi::c_int;
    pub fn atof(nptr: *const core::ffi::c_char) -> f64;
    pub fn atoi(nptr: *const core::ffi::c_char) -> core::ffi::c_int;
    pub fn atol(nptr: *const core::ffi::c_char) -> core::ffi::c_long;
    pub fn atoll(nptr: *const core::ffi::c_char) -> core::ffi::c_longlong;
    pub fn strfromd(s: *mut core::ffi::c_char, n: usize, format: *const core::ffi::c_char, fp: f64) -> core::ffi::c_int;
    pub fn strfromf(s: *mut core::ffi::c_char, n: usize, format: *const core::ffi::c_char, fp: f32) -> core::ffi::c_int;
    pub fn strtod(nptr: *const core::ffi::c_char, endptr: *mut *mut core::ffi::c_char) -> f64;
    pub fn strtof(nptr: *const core::ffi::c_char, endptr: *mut *mut core::ffi::c_char) -> f32;
    pub fn strtol(nptr: *const core::ffi::c_char, endptr: *mut *mut core::ffi::c_char, base: core::ffi::c_int) -> core::ffi::c_long;
    pub fn strtoll(nptr: *const core::ffi::c_char, endptr: *mut *mut core::ffi::c_char, base: core::ffi::c_int) -> core::ffi::c_longlong;
    pub fn strtoul(nptr: *const core::ffi::c_char, endptr: *mut *mut core::ffi::c_char, base: core::ffi::c_int) -> core::ffi::c_ulong;
    pub fn strtoull(nptr: *const core::ffi::c_char, endptr: *mut *mut core::ffi::c_char, base: core::ffi::c_int) -> core::ffi::c_ulonglong;
    pub fn rand() -> core::ffi::c_int;
    pub fn srand(seed: core::ffi::c_uint);
    pub fn aligned_alloc(alignment: usize, size: usize) -> *mut core::ffi::c_void;
    pub fn calloc(nmemb: usize, size: usize) -> *mut core::ffi::c_void;
    pub fn free(ptr: *mut core::ffi::c_void);
    pub fn free_sized(ptr: *mut core::ffi::c_void, size: usize);
    pub fn free_aligned_sized(ptr: *mut core::ffi::c_void, alignment: usize, size: usize);
    pub fn malloc(size: usize) -> *mut core::ffi::c_void;
    pub fn realloc(ptr: *mut core::ffi::c_void, size: usize) -> *mut core::ffi::c_void;
    pub fn memalignment(p: *const core::ffi::c_void) -> usize;
    pub fn abort() -> !;
    pub fn atexit(func: ::core::option::Option<unsafe extern "C" fn()>) -> core::ffi::c_int;
    pub fn at_quick_exit(func: ::core::option::Option<unsafe extern "C" fn()>) -> core::ffi::c_int;
    pub fn exit(status: core::ffi::c_int) -> !;
    pub fn _Exit(status: core::ffi::c_int) -> !;
    pub fn quick_exit(status: core::ffi::c_int) -> !;
    pub fn bsearch(key: *const core::ffi::c_void, base: *const core::ffi::c_void, nmemb: usize, size: usize, compar: ::core::option::Option<unsafe extern "C" fn(*const core::ffi::c_void, *const core::ffi::c_void) -> core::ffi::c_int>) -> *mut core::ffi::c_void;
    pub fn qsort(base: *mut core::ffi::c_void, nmemb: usize, size: usize, compar: ::core::option::Option<unsafe extern "C" fn(*const core::ffi::c_void, *const core::ffi::c_void) -> core::ffi::c_int>);
    pub fn getenv(name: *const core::ffi::c_char) -> *mut core::ffi::c_char;
    pub fn system(command: *const core::ffi::c_char) -> core::ffi::c_int;
    pub fn abs(j: core::ffi::c_int) -> core::ffi::c_int;
    pub fn labs(j: core::ffi::c_long) -> core::ffi::c_long;
    pub fn llabs(j: core::ffi::c_longlong) -> core::ffi::c_longlong;
    pub fn div(numer: core::ffi::c_int, denom: core::ffi::c_int) -> div_t;
    pub fn ldiv(numer: core::ffi::c_long, denom: core::ffi::c_long) -> ldiv_t;
    pub fn lldiv(numer: core::ffi::c_longlong, denom: core::ffi::c_longlong) -> lldiv_t;
    pub fn mblen(s: *const core::ffi::c_char, n: usize) -> core::ffi::c_int;
    pub fn mbtowc(pwc: *mut wchar_t, s: *const core::ffi::c_char, n: usize) -> core::ffi::c_int;
    pub fn wctomb(s: *mut core::ffi::c_char, wc: wchar_t) -> core::ffi::c_int;
    pub fn mbstowcs(pwcs: *mut wchar_t, s: *const core::ffi::c_char, n: usize) -> usize;
    pub fn wcstombs(s: *mut core::ffi::c_char, pwcs: *const wchar_t, n: usize) -> usize;
    pub fn memccpy(s1: *mut core::ffi::c_void, s2: *const core::ffi::c_void, c: core::ffi::c_int, n: usize) -> *mut core::ffi::c_void;
    pub fn strcpy(s1: *mut core::ffi::c_char, s2: *const core::ffi::c_char) -> *mut core::ffi::c_char;
    pub fn strncpy(s1: *mut core::ffi::c_char, s2: *const core::ffi::c_char, n: usize) -> *mut core::ffi::c_char;
    pub fn strdup(s: *const core::ffi::c_char) -> *mut core::ffi::c_char;
    pub fn strndup(s: *const core::ffi::c_char, size: usize) -> *mut core::ffi::c_char;
    pub fn strcat(s1: *mut core::ffi::c_char, s2: *const core::ffi::c_char) -> *mut core::ffi::c_char;
    pub fn strncat(s1: *mut core::ffi::c_char, s2: *const core::ffi::c_char, n: usize) -> *mut core::ffi::c_char;
    pub fn strcmp(s1: *const core::ffi::c_char, s2: *const core::ffi::c_char) -> core::ffi::c_int;
    pub fn strncmp(s1: *const core::ffi::c_char, s2: *const core::ffi::c_char, n: usize) -> core::ffi::c_int;
    pub fn strcoll(s1: *const core::ffi::c_char, s2: *const core::ffi::c_char) -> core::ffi::c_int;
    pub fn strxfrm(s1: *mut core::ffi::c_char, s2: *const core::ffi::c_char, n: usize) -> usize;
    pub fn memchr(s: *const core::ffi::c_void, c: core::ffi::c_int, n: usize) -> *mut core::ffi::c_void;
    pub fn strchr(s: *const core::ffi::c_char, c: core::ffi::c_int) -> *mut core::ffi::c_char;
    pub fn strcspn(s1: *const core::ffi::c_char, s2: *const core::ffi::c_char) -> usize;
    pub fn strpbrk(s1: *const core::ffi::c_char, s2: *const core::ffi::c_char) -> *mut core::ffi::c_char;
    pub fn strrchr(s: *const core::ffi::c_char, c: core::ffi::c_int) -> *mut core::ffi::c_char;
    pub fn strspn(s1: *const core::ffi::c_char, s2: *const core::ffi::c_char) -> usize;
    pub fn strstr(s1: *const core::ffi::c_char, s2: *const core::ffi::c_char) -> *mut core::ffi::c_char;
    pub fn strtok(s1: *mut core::ffi::c_char, s2: *const core::ffi::c_char) -> *mut core::ffi::c_char;
    pub fn memset_explicit(s: *mut core::ffi::c_void, c: core::ffi::c_int, n: usize) -> *mut core::ffi::c_void;
    pub fn strlen(s: *const core::ffi::c_char) -> usize;
    pub fn strerror(errnum: core::ffi::c_int) -> *mut core::ffi::c_char;
    pub fn cnd_broadcast(cond: *mut cnd_t) -> core::ffi::c_int;
    pub fn cnd_destroy(cond: *mut cnd_t);
    pub fn cnd_init(cond: *mut cnd_t) -> core::ffi::c_int;
    pub fn cnd_signal(cond: *mut cnd_t) -> core::ffi::c_int;
    pub fn cnd_timedwait(cond: *mut cnd_t, mtx: *mut mtx_t, ts: *const timespec) -> core::ffi::c_int;
    pub fn cnd_wait(cond: *mut cnd_t, mtx: *mut mtx_t) -> core::ffi::c_int;
    pub fn mtx_destroy(mtx: *mut mtx_t);
    pub fn mtx_init(mtx: *mut mtx_t, type_: core::ffi::c_int) -> core::ffi::c_int;
    pub fn mtx_lock(mtx: *mut mtx_t) -> core::ffi::c_int;
    pub fn mtx_timedlock(mtx: *mut mtx_t, ts: *const timespec) -> core::ffi::c_int;
    pub fn mtx_trylock(mtx: *mut mtx_t) -> core::ffi::c_int;
    pub fn mtx_unlock(mtx: *mut mtx_t) -> core::ffi::c_int;
    pub fn thrd_create(thr: *mut thrd_t, func: thrd_start_t, arg: *mut core::ffi::c_void) -> core::ffi::c_int;
    pub fn thrd_current() -> thrd_t;
    pub fn thrd_detach(thr: thrd_t) -> core::ffi::c_int;
    pub fn thrd_equal(thr0: thrd_t, thr1: thrd_t) -> core::ffi::c_int;
    pub fn thrd_exit(res: core::ffi::c_int) -> !;
    pub fn thrd_join(thr: thrd_t, res: *mut core::ffi::c_int) -> core::ffi::c_int;
    pub fn thrd_sleep(duration: *const timespec, remaining: *mut timespec) -> core::ffi::c_int;
    pub fn thrd_yield();
    pub fn tss_create(key: *mut tss_t, dtor: tss_dtor_t) -> core::ffi::c_int;
    pub fn tss_delete(key: tss_t);
    pub fn tss_get(key: tss_t) -> *mut core::ffi::c_void;
    pub fn tss_set(key: tss_t, val: *mut core::ffi::c_void) -> core::ffi::c_int;
    pub fn clock() -> clock_t;
    pub fn difftime(time1: time_t, time0: time_t) -> f64;
    pub fn mktime(timeptr: *mut tm) -> time_t;
    pub fn timegm(timeptr: *mut tm) -> time_t;
    pub fn time(timer: *mut time_t) -> time_t;
    pub fn timespec_get(ts: *mut timespec, base: core::ffi::c_int) -> core::ffi::c_int;
    pub fn timespec_getres(ts: *mut timespec, base: core::ffi::c_int) -> core::ffi::c_int;
    pub fn asctime(timeptr: *const tm) -> *mut core::ffi::c_char;
    pub fn ctime(timer: *const time_t) -> *mut core::ffi::c_char;
    pub fn gmtime(timer: *const time_t) -> *mut tm;
    pub fn gmtime_r(timer: *const time_t, buf: *mut tm) -> *mut tm;
    pub fn localtime(timer: *const time_t) -> *mut tm;
    pub fn localtime_r(timer: *const time_t, buf: *mut tm) -> *mut tm;
    pub fn strftime(s: *mut core::ffi::c_char, maxsize: usize, format: *const core::ffi::c_char, timeptr: *const tm) -> usize;
    pub fn mbrtoc8(pc8: *mut char8_t, s: *const core::ffi::c_char, n: usize, ps: *mut mbstate_t) -> usize;
    pub fn c8rtomb(s: *mut core::ffi::c_char, c8: char8_t, ps: *mut mbstate_t) -> usize;
    pub fn mbrtoc16(pc16: *mut char16_t, s: *const core::ffi::c_char, n: usize, ps: *mut mbstate_t) -> usize;
    pub fn c16rtomb(s: *mut core::ffi::c_char, c16: char16_t, ps: *mut mbstate_t) -> usize;
    pub fn mbrtoc32(pc32: *mut char32_t, s: *const core::ffi::c_char, n: usize, ps: *mut mbstate_t) -> usize;
    pub fn c32rtomb(s: *mut core::ffi::c_char, c32: char32_t, ps: *mut mbstate_t) -> usize;
    pub fn fwprintf(stream: *mut FILE, format: *const wchar_t, ...) -> core::ffi::c_int;
    pub fn fwscanf(stream: *mut FILE, format: *const wchar_t, ...) -> core::ffi::c_int;
    pub fn swprintf(s: *mut wchar_t, n: usize, format: *const wchar_t, ...) -> core::ffi::c_int;
    pub fn swscanf(s: *const wchar_t, format: *const wchar_t, ...) -> core::ffi::c_int;
    pub fn vfwprintf(stream: *mut FILE, format: *const wchar_t, arg: va_list) -> core::ffi::c_int;
    pub fn vfwscanf(stream: *mut FILE, format: *const wchar_t, arg: va_list) -> core::ffi::c_int;
    pub fn vswprintf(s: *mut wchar_t, n: usize, format: *const wchar_t, arg: va_list) -> core::ffi::c_int;
    pub fn vswscanf(s: *const wchar_t, format: *const wchar_t, arg: va_list) -> core::ffi::c_int;
    pub fn fgetwc(stream: *mut FILE) -> wint_t;
    pub fn fgetws(s: *mut wchar_t, n: core::ffi::c_int, stream: *mut FILE) -> *mut wchar_t;
    pub fn fputwc(c: wchar_t, stream: *mut FILE) -> wint_t;
    pub fn fputws(s: *const wchar_t, stream: *mut FILE) -> core::ffi::c_int;
    pub fn fwide(stream: *mut FILE, mode: core::ffi::c_int) -> core::ffi::c_int;
    pub fn getwc(stream: *mut FILE) -> wint_t;
    pub fn putwc(c: wchar_t, stream: *mut FILE) -> wint_t;
    pub fn ungetwc(c: wint_t, stream: *mut FILE) -> wint_t;
    pub fn wcstod(nptr: *const wchar_t, endptr: *mut *mut wchar_t) -> f64;
    pub fn wcstof(nptr: *const wchar_t, endptr: *mut *mut wchar_t) -> f32;
    pub fn wcstol(nptr: *const wchar_t, endptr: *mut *mut wchar_t, base: core::ffi::c_int) -> core::ffi::c_long;
    pub fn wcstoll(nptr: *const wchar_t, endptr: *mut *mut wchar_t, base: core::ffi::c_int) -> core::ffi::c_longlong;
    pub fn wcstoul(nptr: *const wchar_t, endptr: *mut *mut wchar_t, base: core::ffi::c_int) -> core::ffi::c_ulong;
    pub fn wcstoull(nptr: *const wchar_t, endptr: *mut *mut wchar_t, base: core::ffi::c_int) -> core::ffi::c_ulonglong;
    pub fn wcscpy(s1: *mut wchar_t, s2: *const wchar_t) -> *mut wchar_t;
    pub fn wcsncpy(s1: *mut wchar_t, s2: *const wchar_t, n: usize) -> *mut wchar_t;
    pub fn wmemcpy(s1: *mut wchar_t, s2: *const wchar_t, n: usize) -> *mut wchar_t;
    pub fn wmemmove(s1: *mut wchar_t, s2: *const wchar_t, n: usize) -> *mut wchar_t;
    pub fn wcscat(s1: *mut wchar_t, s2: *const wchar_t) -> *mut wchar_t;
    pub fn wcsncat(s1: *mut wchar_t, s2: *const wchar_t, n: usize) -> *mut wchar_t;
    pub fn wcscmp(s1: *const wchar_t, s2: *const wchar_t) -> core::ffi::c_int;
    pub fn wcsncmp(s1: *const wchar_t, s2: *const wchar_t, n: usize) -> core::ffi::c_int;
    pub fn wcscoll(s1: *const wchar_t, s2: *const wchar_t) -> core::ffi::c_int;
    pub fn wcsxfrm(s1: *mut wchar_t, s2: *const wchar_t, n: usize) -> usize;
    pub fn wmemcmp(s1: *const wchar_t, s2: *const wchar_t, n: usize) -> core::ffi::c_int;
    pub fn wcschr(s: *const wchar_t, c: wchar_t) -> *mut wchar_t;
    pub fn wcscspn(s1: *const wchar_t, s2: *const wchar_t) -> usize;
    pub fn wcspbrk(s1: *const wchar_t, s2: *const wchar_t) -> *mut wchar_t;
    pub fn wcsrchr(s: *const wchar_t, c: wchar_t) -> *mut wchar_t;
    pub fn wcsspn(s1: *const wchar_t, s2: *const wchar_t) -> usize;
    pub fn wcsstr(s1: *const wchar_t, s2: *const wchar_t) -> *mut wchar_t;
    pub fn wcstok(s1: *mut wchar_t, s2: *const wchar_t, ptr: *mut *mut wchar_t) -> *mut wchar_t;
    pub fn wmemchr(s: *const wchar_t, c: wchar_t, n: usize) -> *mut wchar_t;
    pub fn wcslen(s: *const wchar_t) -> usize;
    pub fn wmemset(s: *mut wchar_t, c: wchar_t, n: usize) -> *mut wchar_t;
    pub fn wcsftime(s: *mut wchar_t, maxsize: usize, format: *const wchar_t, timeptr: *const tm) -> usize;
    pub fn btowc(c: core::ffi::c_int) -> wint_t;
    pub fn wctob(c: wint_t) -> core::ffi::c_int;
    pub fn mbsinit(ps: *const mbstate_t) -> core::ffi::c_int;
    pub fn mbrlen(s: *const core::ffi::c_char, n: usize, ps: *mut mbstate_t) -> usize;
    pub fn mbrtowc(pwc: *mut wchar_t, s: *const core::ffi::c_char, n: usize, ps: *mut mbstate_t) -> usize;
    pub fn wcrtomb(s: *mut core::ffi::c_char, wc: wchar_t, ps: *mut mbstate_t) -> usize;
    pub fn mbsrtowcs(dst: *mut wchar_t, src: *mut *const core::ffi::c_char, len: usize, ps: *mut mbstate_t) -> usize;
    pub fn wcsrtombs(dst: *mut core::ffi::c_char, src: *mut *const wchar_t, len: usize, ps: *mut mbstate_t) -> usize;
    pub fn iswalnum(wc: wint_t) -> core::ffi::c_int;
    pub fn iswalpha(wc: wint_t) -> core::ffi::c_int;
    pub fn iswblank(wc: wint_t) -> core::ffi::c_int;
    pub fn iswcntrl(wc: wint_t) -> core::ffi::c_int;
    pub fn iswdigit(wc: wint_t) -> core::ffi::c_int;
    pub fn iswgraph(wc: wint_t) -> core::ffi::c_int;
    pub fn iswlower(wc: wint_t) -> core::ffi::c_int;
    pub fn iswprint(wc: wint_t) -> core::ffi::c_int;
    pub fn iswpunct(wc: wint_t) -> core::ffi::c_int;
    pub fn iswspace(wc: wint_t) -> core::ffi::c_int;
    pub fn iswupper(wc: wint_t) -> core::ffi::c_int;
    pub fn iswxdigit(wc: wint_t) -> core::ffi::c_int;
    pub fn iswctype(wc: wint_t, desc: wctype_t) -> core::ffi::c_int;
    pub fn wctype(property: *const core::ffi::c_char) -> wctype_t;
    pub fn towlower(wc: wint_t) -> wint_t;
    pub fn towupper(wc: wint_t) -> wint_t;
    pub fn towctrans(wc: wint_t, desc: wctrans_t) -> wint_t;
    pub fn wctrans(property: *const core::ffi::c_char) -> wctrans_t;
}
pub mod signatures {
    #[allow(unused_imports)]
    use super::*;
    pub type n_result_text = unsafe extern "C" fn(n_result, *mut u8, u64) -> n_result;
    pub type n_frame_head = unsafe extern "C" fn(n_schema, u64, u64) -> n_frame;
    pub type n_frame_is = unsafe extern "C" fn(*const n_frame, n_schema) -> bool;
    pub type n_frame_fits = unsafe extern "C" fn(*const n_frame, u64) -> bool;
    pub type n_frame_payload = unsafe extern "C" fn(*const n_frame) -> *const core::ffi::c_void;
    pub type n_frame_handles = unsafe extern "C" fn(*const n_frame) -> *const n_handle;
    pub type n_frame_slice_fits = unsafe extern "C" fn(*const n_frame, n_frame_slice, u64) -> bool;
    pub type n_frame_text = unsafe extern "C" fn(*const n_frame, n_frame_slice) -> n_text;
    pub type n_frame_build_begin = unsafe extern "C" fn(*mut n_frame_build, u64, u64) -> *mut core::ffi::c_void;
    pub type n_frame_build_bytes = unsafe extern "C" fn(*mut n_frame_build, *const core::ffi::c_void, u64, u64) -> n_frame_slice;
    pub type n_frame_build_text = unsafe extern "C" fn(*mut n_frame_build, n_text) -> n_frame_slice;
    pub type n_frame_build_room = unsafe extern "C" fn(*mut n_frame_build, u64, u64, *mut n_frame_slice) -> *mut core::ffi::c_void;
    pub type n_frame_build_end = unsafe extern "C" fn(*mut n_frame_build, n_schema, *const n_handle, u64, *mut *mut n_frame, *mut u64) -> n_result;
    pub type n_frame_close = unsafe extern "C" fn(*const n_frame, u64);
    pub type n_frame_array = unsafe extern "C" fn(*const n_frame, n_frame_slice, u64) -> *const core::ffi::c_void;
    pub type n_pack_bound = unsafe extern "C" fn(u64) -> u64;
    pub type n_pack_begin = unsafe extern "C" fn(*mut n_pack, u64, u64, u64) -> n_result;
    pub type n_pack_put = unsafe extern "C" fn(*mut n_pack, u64, *const core::ffi::c_void, u64);
    pub type n_pack_take = unsafe extern "C" fn(*mut n_pack, u64) -> *mut core::ffi::c_void;
    pub type n_pack_text = unsafe extern "C" fn(*mut n_pack, n_text, *mut n_text) -> bool;
    pub type n_pack_frame_text = unsafe extern "C" fn(*mut n_pack, *const n_frame, n_frame_slice, *mut n_text) -> bool;
    pub type n_handle_close = unsafe extern "C" fn(n_handle) -> n_result;
    pub type n_handle_duplicate = unsafe extern "C" fn(n_handle, u64, *mut n_handle) -> n_result;
    pub type n_handle_query = unsafe extern "C" fn(n_handle, n_text, *mut n_frame, u64) -> n_result;
    pub type n_handle_watch = unsafe extern "C" fn(n_handle, u64, n_handle, u64) -> n_result;
    pub type n_handle_open = unsafe extern "C" fn(n_handle, n_text, u64, *const n_frames, *mut n_handle) -> n_result;
    pub type n_object_create = unsafe extern "C" fn(n_text, n_handle, *const n_frames, *mut n_handle) -> n_result;
    pub type n_handle_call = unsafe extern "C" fn(n_handle, u64, *mut core::ffi::c_void, u64) -> n_result;
    pub type n_library_load = unsafe extern "C" fn(n_handle, n_handle, *mut n_frame, u64, *mut *const n_image) -> n_result;
    pub type n_image_attach = unsafe extern "C" fn(*const n_image) -> n_result;
    pub type n_image_symbol = unsafe extern "C" fn(*const n_image, n_text, *const u8, u64, *mut *mut core::ffi::c_void) -> n_result;
    pub type n_image_prepare = unsafe extern "C" fn(*const n_range, u64) -> n_result;
    pub type n_image_release = unsafe extern "C" fn(*const n_range, u64) -> n_result;
    pub type n_process_startup = unsafe extern "C" fn() -> *const n_startup_frame;
    pub type n_process_launch = unsafe extern "C" fn(*const n_launch, *mut n_handle) -> n_result;
    pub type n_destructor_record = unsafe extern "C" fn(*const u64);
    pub type n_process_exit = unsafe extern "C" fn(i64) -> !;
    pub type n_process_exit_now = unsafe extern "C" fn(i64) -> !;
    pub type n_log = unsafe extern "C" fn(n_text) -> n_result;
    pub type n_thread_create = unsafe extern "C" fn(n_handle, ::core::option::Option<n_thread_entry>, *mut core::ffi::c_void, u64, *mut n_handle) -> n_result;
    pub type n_thread_exit = unsafe extern "C" fn() -> !;
    pub type n_thread_self = unsafe extern "C" fn() -> n_handle;
    pub type n_cpu_index = unsafe extern "C" fn() -> u64;
    pub type n_random = unsafe extern "C" fn(*mut u8, u64) -> n_result;
    pub type n_cq_wait = unsafe extern "C" fn(n_handle, *mut n_completion, u64, u64, u64) -> n_result;
    pub type n_io_enter = unsafe extern "C" fn(n_handle, u64, u64, u64) -> n_result;
    pub type n_io_call = unsafe extern "C" fn(*const n_io_sqe, *mut u64) -> n_result;
    pub type n_wait_on_address = unsafe extern "C" fn(*const u64, u64, u64) -> n_result;
    pub type n_wake_address = unsafe extern "C" fn(*const u64, u64) -> n_result;
    pub type n_memory_reserve = unsafe extern "C" fn(n_handle, u64, u64, u64, u64, u64, *mut *mut core::ffi::c_void) -> n_result;
    pub type n_memory_commit = unsafe extern "C" fn(n_handle, *mut core::ffi::c_void, u64, u64) -> n_result;
    pub type n_memory_decommit = unsafe extern "C" fn(n_handle, *mut core::ffi::c_void, u64) -> n_result;
    pub type n_memory_protect = unsafe extern "C" fn(n_handle, *mut core::ffi::c_void, u64, u64) -> n_result;
    pub type n_memory_written = unsafe extern "C" fn(n_handle, *mut core::ffi::c_void, u64, *mut u64, u64) -> n_result;
    pub type n_memory_release = unsafe extern "C" fn(n_handle, *mut core::ffi::c_void, u64) -> n_result;
    pub type n_memory_address_end = unsafe extern "C" fn() -> u64;
    pub type n_memory_page_bytes = unsafe extern "C" fn() -> u64;
    pub type n_section_map = unsafe extern "C" fn(n_handle, n_handle, u64, u64, u64, *mut *mut core::ffi::c_void) -> n_result;
    pub type n_code_install = unsafe extern "C" fn(n_handle, *const super::n_code_install) -> n_result;
    pub type n_job_terminate = unsafe extern "C" fn(n_handle) -> n_result;
    pub type n_alloc = unsafe extern "C" fn(u64, u64, *mut *mut core::ffi::c_void) -> n_result;
    pub type n_realloc = unsafe extern "C" fn(*mut *mut core::ffi::c_void, u64, u64) -> n_result;
    pub type n_free = unsafe extern "C" fn(*mut core::ffi::c_void);
    pub type n_clock_monotonic = unsafe extern "C" fn() -> u64;
    pub type n_clock_boot = unsafe extern "C" fn() -> u64;
    pub type n_clock_wall = unsafe extern "C" fn() -> i64;
    pub type n_clock_after = unsafe extern "C" fn(u64) -> u64;
    pub type n_clock_counter_hz = unsafe extern "C" fn() -> u64;
    pub type n_clock_machine_offset = unsafe extern "C" fn(*mut i64) -> i64;
    pub type n_clock_changes = unsafe extern "C" fn() -> *const u64;
    pub type n_sleep_until = unsafe extern "C" fn(u64);
    pub type n_time_zone_user = unsafe extern "C" fn() -> *const n_time_zone;
    pub type n_time_zone_find = unsafe extern "C" fn(n_text) -> *const n_time_zone;
    pub type n_time_zone_name_at = unsafe extern "C" fn(u64) -> n_text;
    pub type n_time_zone_name = unsafe extern "C" fn(*const n_time_zone) -> n_text;
    pub type n_time_zone_offset = unsafe extern "C" fn(*const n_time_zone, i64, *mut super::n_time_zone_offset);
    pub type n_time_zone_instants = unsafe extern "C" fn(*const n_time_zone, i64, *mut i64) -> u64;
    pub type n_time_zone_transition_after = unsafe extern "C" fn(*const n_time_zone, i64) -> i64;
    pub type n_time_zone_listed = unsafe extern "C" fn(u64) -> *const n_time_zone;
    pub type n_time_zone_country_at = unsafe extern "C" fn(*const n_time_zone, u64) -> n_text;
    pub type n_path_to_url = unsafe extern "C" fn(n_text, *mut u8, u64) -> n_result;
    pub type n_path_from_url = unsafe extern "C" fn(n_text, *mut u8, u64) -> n_result;
    pub type n_channel_create = unsafe extern "C" fn(n_handle, *mut n_handle, *mut n_handle) -> n_result;
    pub type n_channel_send = unsafe extern "C" fn(n_handle, *const n_frame, u64) -> n_result;
    pub type n_channel_receive = unsafe extern "C" fn(n_handle, *mut n_frame, u64, u64) -> n_result;
    pub type n_channel_take = unsafe extern "C" fn(n_handle, bool, *mut n_frame, *mut *mut n_frame, *mut u64) -> n_result;
    pub type n_atomic_load = unsafe extern "C" fn(u64, *const core::ffi::c_void, *mut core::ffi::c_void);
    pub type n_atomic_store = unsafe extern "C" fn(u64, *mut core::ffi::c_void, *const core::ffi::c_void);
    pub type n_atomic_exchange = unsafe extern "C" fn(u64, *mut core::ffi::c_void, *const core::ffi::c_void, *mut core::ffi::c_void);
    pub type n_atomic_compare_exchange = unsafe extern "C" fn(u64, *mut core::ffi::c_void, *mut core::ffi::c_void, *const core::ffi::c_void) -> bool;
    pub type n_stack_prepare = unsafe extern "C" fn(*mut n_stack_point, *mut core::ffi::c_void, u64, ::core::option::Option<n_stack_entry>, *mut core::ffi::c_void) -> n_result;
    pub type n_stack_switch = unsafe extern "C" fn(*mut n_stack_point, *const n_stack_point);
    pub type n_stack_trace = unsafe extern "C" fn(*mut u64, u64) -> u64;
    pub type n_parallel_run = unsafe extern "C" fn(*const super::n_parallel_run) -> n_result;
    pub type n_parallel_count = unsafe extern "C" fn(u64);
    pub type n_parallel_worker = unsafe extern "C" fn() -> u64;
    pub type n_parallel_helpers = unsafe extern "C" fn() -> u64;
    pub type n_unwind_raise = unsafe extern "C" fn(*mut n_unwind_exception);
    pub type n_unwind_resume = unsafe extern "C" fn(*mut n_unwind_exception) -> !;
    pub type n_unwind_discard = unsafe extern "C" fn(*mut n_unwind_exception);
    pub type n_service_connect = unsafe extern "C" fn(n_handle, u64, u64, n_text, *mut n_handle) -> n_result;
    pub type n_service_connect_system = unsafe extern "C" fn(n_text, *mut n_handle) -> n_result;
    pub type n_service_call = unsafe extern "C" fn(n_handle, n_text, *mut n_frame, u64, *mut n_frame, u64, *mut *mut n_frame) -> n_result;
    pub type n_service_build_call = unsafe extern "C" fn(*mut n_frame_build, n_schema, *const n_handle, u64, n_handle, n_text, *mut n_frame, u64, *mut *mut n_frame) -> n_result;
    pub type n_service_build_result = unsafe extern "C" fn(*mut n_frame_build, n_schema, *const n_handle, u64, n_handle, n_text) -> n_result;
    pub type n_service_build_send = unsafe extern "C" fn(*mut n_frame_build, n_schema, *const n_handle, u64, n_handle) -> n_result;
    pub type n_service_query_call = unsafe extern "C" fn(n_handle, n_text, n_text, n_schema, u64, *mut n_frame, u64, *mut *mut n_frame) -> n_result;
    pub type n_service_answer_free = unsafe extern "C" fn(*mut n_frame, u64, *const n_frame);
    pub type n_service_watch = unsafe extern "C" fn(n_handle, n_text, *mut n_handle) -> n_result;
    pub type n_file_ask = unsafe extern "C" fn(u64, u64, n_handle, n_text, u64, *mut n_handle) -> n_result;
    pub type n_file_take = unsafe extern "C" fn(n_handle, u64, *mut *mut n_file_choice) -> n_result;
    pub type n_program_open = unsafe extern "C" fn(*const n_open_item, u64, u64, *mut n_handle) -> n_result;
    pub type n_program_open_take = unsafe extern "C" fn(n_handle) -> n_result;
    pub type n_services_query = unsafe extern "C" fn(n_handle, u64, *mut *mut n_service_status) -> n_result;
    pub type n_services_control = unsafe extern "C" fn(n_handle, u64, u64, n_text, u64, u64, bool, n_handle) -> n_result;
    pub type n_accounts_query = unsafe extern "C" fn(n_handle, n_text, u64, *mut *mut n_account) -> n_result;
    pub type n_accounts_create = unsafe extern "C" fn(n_handle, n_text, n_text, bool, bool, n_handle, u64, *mut *mut n_account) -> n_result;
    pub type n_accounts_set_admin = unsafe extern "C" fn(n_handle, u64, bool, n_handle) -> n_result;
    pub type n_accounts_verify = unsafe extern "C" fn(n_handle, n_text, n_text, u64, *mut *mut n_account) -> n_result;
    pub type n_session_end = unsafe extern "C" fn(n_handle, n_handle) -> n_result;
    pub type n_machine_power = unsafe extern "C" fn(n_handle, u64, bool, n_handle) -> n_result;
    pub type n_device_check = unsafe extern "C" fn(*const u8, u64) -> n_result;
    pub type n_device_prop_find = unsafe extern "C" fn(*const n_device, n_text, u64) -> *const n_device_prop;
    pub type n_device_number = unsafe extern "C" fn(*const n_device, n_text, *mut u64) -> bool;
    pub type n_device_rules_score = unsafe extern "C" fn(*const n_device, *const n_device_term, u64) -> u64;
    pub type n_device_list_open = unsafe extern "C" fn(*mut *mut n_device_list) -> n_result;
    pub type n_device_list_close = unsafe extern "C" fn(*mut n_device_list);
    pub type n_device_list_update = unsafe extern "C" fn(*mut n_device_list, n_handle) -> n_result;
    pub type n_device_list_generation = unsafe extern "C" fn(*const n_device_list) -> u64;
    pub type n_device_list_count = unsafe extern "C" fn(*const n_device_list) -> u64;
    pub type n_device_list_at = unsafe extern "C" fn(*const n_device_list, u64) -> *const n_device;
    pub type n_device_list_find = unsafe extern "C" fn(*const n_device_list, u64) -> *const n_device;
    pub type n_acpi_evaluate = unsafe extern "C" fn(n_handle, u64, n_text, *const n_acpi_value, u64, *const u8, u64, *mut u8, u64) -> n_result;
    pub type n_cpu_write_combining_drain = unsafe extern "C" fn();
    pub type n_cpu_cache_write_back = unsafe extern "C" fn(*const u8, u64);
    pub type n_pci_read_info = unsafe extern "C" fn(n_handle, *mut n_pci_info) -> n_result;
    pub type n_pci_config_read = unsafe extern "C" fn(n_handle, u64, u64, u64) -> n_result;
    pub type n_pci_config_write = unsafe extern "C" fn(n_handle, u64, u64, u64) -> n_result;
    pub type n_pack_language_texts = unsafe extern "C" fn(*mut n_pack, *const n_frame, n_frame_slice, *mut *const n_language_text, *mut u64) -> bool;
    pub type n_language_get = unsafe extern "C" fn(u64, *mut *mut n_language) -> n_result;
    pub type n_language_choose = unsafe extern "C" fn(n_text, *const n_text, u64, u64) -> n_result;
    pub type n_setting_get = unsafe extern "C" fn(n_text, n_text, u64, *mut *mut n_setting) -> n_result;
    pub type n_setting_rows = unsafe extern "C" fn(n_text, u64, *mut *mut n_setting) -> n_result;
    pub type n_setting_changes = unsafe extern "C" fn() -> u64;
    pub type n_setting_watch = unsafe extern "C" fn(n_handle, u64) -> n_result;
    pub type n_setting_declarations = unsafe extern "C" fn(n_handle, u64, *mut *mut n_setting_decl) -> n_result;
    pub type n_setting_set = unsafe extern "C" fn(n_handle, *const n_setting_change, n_handle) -> n_result;
    pub type n_setting_end = unsafe extern "C" fn(n_handle, n_text, n_text, bool) -> n_result;
    pub type n_setting_owner_open = unsafe extern "C" fn(n_handle, u64, *mut *mut n_setting_owner) -> n_result;
    pub type n_setting_owner_declare = unsafe extern "C" fn(*mut n_setting_owner, *const n_setting_decl, u64, u64) -> n_result;
    pub type n_setting_owner_take = unsafe extern "C" fn(*mut n_setting_owner, u64, *mut *mut n_setting_apply) -> n_result;
    pub type n_setting_owner_answer = unsafe extern "C" fn(*mut n_setting_owner, u64, n_result) -> n_result;
    pub type n_setting_owner_set = unsafe extern "C" fn(*mut n_setting_owner, *const n_setting_change) -> n_result;
    pub type n_setting_owner_close = unsafe extern "C" fn(*mut n_setting_owner);
    pub type n_assert_failed = unsafe extern "C" fn(*const core::ffi::c_char, *const core::ffi::c_char, u64, *const core::ffi::c_char) -> !;
    pub type isalnum = unsafe extern "C" fn(core::ffi::c_int) -> core::ffi::c_int;
    pub type isalpha = unsafe extern "C" fn(core::ffi::c_int) -> core::ffi::c_int;
    pub type isblank = unsafe extern "C" fn(core::ffi::c_int) -> core::ffi::c_int;
    pub type iscntrl = unsafe extern "C" fn(core::ffi::c_int) -> core::ffi::c_int;
    pub type isdigit = unsafe extern "C" fn(core::ffi::c_int) -> core::ffi::c_int;
    pub type isgraph = unsafe extern "C" fn(core::ffi::c_int) -> core::ffi::c_int;
    pub type islower = unsafe extern "C" fn(core::ffi::c_int) -> core::ffi::c_int;
    pub type isprint = unsafe extern "C" fn(core::ffi::c_int) -> core::ffi::c_int;
    pub type ispunct = unsafe extern "C" fn(core::ffi::c_int) -> core::ffi::c_int;
    pub type isspace = unsafe extern "C" fn(core::ffi::c_int) -> core::ffi::c_int;
    pub type isupper = unsafe extern "C" fn(core::ffi::c_int) -> core::ffi::c_int;
    pub type isxdigit = unsafe extern "C" fn(core::ffi::c_int) -> core::ffi::c_int;
    pub type tolower = unsafe extern "C" fn(core::ffi::c_int) -> core::ffi::c_int;
    pub type toupper = unsafe extern "C" fn(core::ffi::c_int) -> core::ffi::c_int;
    pub type n_errno_address = unsafe extern "C" fn() -> *mut core::ffi::c_int;
    pub type feclearexcept = unsafe extern "C" fn(core::ffi::c_int) -> core::ffi::c_int;
    pub type fegetexceptflag = unsafe extern "C" fn(*mut fexcept_t, core::ffi::c_int) -> core::ffi::c_int;
    pub type feraiseexcept = unsafe extern "C" fn(core::ffi::c_int) -> core::ffi::c_int;
    pub type fesetexcept = unsafe extern "C" fn(core::ffi::c_int) -> core::ffi::c_int;
    pub type fesetexceptflag = unsafe extern "C" fn(*const fexcept_t, core::ffi::c_int) -> core::ffi::c_int;
    pub type fetestexceptflag = unsafe extern "C" fn(*const fexcept_t, core::ffi::c_int) -> core::ffi::c_int;
    pub type fetestexcept = unsafe extern "C" fn(core::ffi::c_int) -> core::ffi::c_int;
    pub type fegetmode = unsafe extern "C" fn(*mut femode_t) -> core::ffi::c_int;
    pub type fegetround = unsafe extern "C" fn() -> core::ffi::c_int;
    pub type fesetmode = unsafe extern "C" fn(*const femode_t) -> core::ffi::c_int;
    pub type fesetround = unsafe extern "C" fn(core::ffi::c_int) -> core::ffi::c_int;
    pub type fegetenv = unsafe extern "C" fn(*mut fenv_t) -> core::ffi::c_int;
    pub type feholdexcept = unsafe extern "C" fn(*mut fenv_t) -> core::ffi::c_int;
    pub type fesetenv = unsafe extern "C" fn(*const fenv_t) -> core::ffi::c_int;
    pub type feupdateenv = unsafe extern "C" fn(*const fenv_t) -> core::ffi::c_int;
    pub type imaxabs = unsafe extern "C" fn(intmax_t) -> intmax_t;
    pub type imaxdiv = unsafe extern "C" fn(intmax_t, intmax_t) -> imaxdiv_t;
    pub type strtoimax = unsafe extern "C" fn(*const core::ffi::c_char, *mut *mut core::ffi::c_char, core::ffi::c_int) -> intmax_t;
    pub type strtoumax = unsafe extern "C" fn(*const core::ffi::c_char, *mut *mut core::ffi::c_char, core::ffi::c_int) -> uintmax_t;
    pub type wcstoimax = unsafe extern "C" fn(*const wchar_t, *mut *mut wchar_t, core::ffi::c_int) -> intmax_t;
    pub type wcstoumax = unsafe extern "C" fn(*const wchar_t, *mut *mut wchar_t, core::ffi::c_int) -> uintmax_t;
    pub type setlocale = unsafe extern "C" fn(core::ffi::c_int, *const core::ffi::c_char) -> *mut core::ffi::c_char;
    pub type localeconv = unsafe extern "C" fn() -> *mut lconv;
    pub type acos = unsafe extern "C" fn(f64) -> f64;
    pub type acosf = unsafe extern "C" fn(f32) -> f32;
    pub type asin = unsafe extern "C" fn(f64) -> f64;
    pub type asinf = unsafe extern "C" fn(f32) -> f32;
    pub type atan = unsafe extern "C" fn(f64) -> f64;
    pub type atanf = unsafe extern "C" fn(f32) -> f32;
    pub type atan2 = unsafe extern "C" fn(f64, f64) -> f64;
    pub type atan2f = unsafe extern "C" fn(f32, f32) -> f32;
    pub type acospi = unsafe extern "C" fn(f64) -> f64;
    pub type acospif = unsafe extern "C" fn(f32) -> f32;
    pub type asinpi = unsafe extern "C" fn(f64) -> f64;
    pub type asinpif = unsafe extern "C" fn(f32) -> f32;
    pub type atanpi = unsafe extern "C" fn(f64) -> f64;
    pub type atanpif = unsafe extern "C" fn(f32) -> f32;
    pub type atan2pi = unsafe extern "C" fn(f64, f64) -> f64;
    pub type atan2pif = unsafe extern "C" fn(f32, f32) -> f32;
    pub type cos = unsafe extern "C" fn(f64) -> f64;
    pub type cosf = unsafe extern "C" fn(f32) -> f32;
    pub type sin = unsafe extern "C" fn(f64) -> f64;
    pub type sinf = unsafe extern "C" fn(f32) -> f32;
    pub type tan = unsafe extern "C" fn(f64) -> f64;
    pub type tanf = unsafe extern "C" fn(f32) -> f32;
    pub type cospi = unsafe extern "C" fn(f64) -> f64;
    pub type cospif = unsafe extern "C" fn(f32) -> f32;
    pub type sinpi = unsafe extern "C" fn(f64) -> f64;
    pub type sinpif = unsafe extern "C" fn(f32) -> f32;
    pub type tanpi = unsafe extern "C" fn(f64) -> f64;
    pub type tanpif = unsafe extern "C" fn(f32) -> f32;
    pub type acosh = unsafe extern "C" fn(f64) -> f64;
    pub type acoshf = unsafe extern "C" fn(f32) -> f32;
    pub type asinh = unsafe extern "C" fn(f64) -> f64;
    pub type asinhf = unsafe extern "C" fn(f32) -> f32;
    pub type atanh = unsafe extern "C" fn(f64) -> f64;
    pub type atanhf = unsafe extern "C" fn(f32) -> f32;
    pub type cosh = unsafe extern "C" fn(f64) -> f64;
    pub type coshf = unsafe extern "C" fn(f32) -> f32;
    pub type sinh = unsafe extern "C" fn(f64) -> f64;
    pub type sinhf = unsafe extern "C" fn(f32) -> f32;
    pub type tanh = unsafe extern "C" fn(f64) -> f64;
    pub type tanhf = unsafe extern "C" fn(f32) -> f32;
    pub type exp = unsafe extern "C" fn(f64) -> f64;
    pub type expf = unsafe extern "C" fn(f32) -> f32;
    pub type exp10 = unsafe extern "C" fn(f64) -> f64;
    pub type exp10f = unsafe extern "C" fn(f32) -> f32;
    pub type exp10m1 = unsafe extern "C" fn(f64) -> f64;
    pub type exp10m1f = unsafe extern "C" fn(f32) -> f32;
    pub type exp2 = unsafe extern "C" fn(f64) -> f64;
    pub type exp2f = unsafe extern "C" fn(f32) -> f32;
    pub type exp2m1 = unsafe extern "C" fn(f64) -> f64;
    pub type exp2m1f = unsafe extern "C" fn(f32) -> f32;
    pub type expm1 = unsafe extern "C" fn(f64) -> f64;
    pub type expm1f = unsafe extern "C" fn(f32) -> f32;
    pub type log = unsafe extern "C" fn(f64) -> f64;
    pub type logf = unsafe extern "C" fn(f32) -> f32;
    pub type log10 = unsafe extern "C" fn(f64) -> f64;
    pub type log10f = unsafe extern "C" fn(f32) -> f32;
    pub type log10p1 = unsafe extern "C" fn(f64) -> f64;
    pub type log10p1f = unsafe extern "C" fn(f32) -> f32;
    pub type log1p = unsafe extern "C" fn(f64) -> f64;
    pub type log1pf = unsafe extern "C" fn(f32) -> f32;
    pub type logp1 = unsafe extern "C" fn(f64) -> f64;
    pub type logp1f = unsafe extern "C" fn(f32) -> f32;
    pub type log2 = unsafe extern "C" fn(f64) -> f64;
    pub type log2f = unsafe extern "C" fn(f32) -> f32;
    pub type log2p1 = unsafe extern "C" fn(f64) -> f64;
    pub type log2p1f = unsafe extern "C" fn(f32) -> f32;
    pub type logb = unsafe extern "C" fn(f64) -> f64;
    pub type logbf = unsafe extern "C" fn(f32) -> f32;
    pub type frexp = unsafe extern "C" fn(f64, *mut core::ffi::c_int) -> f64;
    pub type frexpf = unsafe extern "C" fn(f32, *mut core::ffi::c_int) -> f32;
    pub type ilogb = unsafe extern "C" fn(f64) -> core::ffi::c_int;
    pub type ilogbf = unsafe extern "C" fn(f32) -> core::ffi::c_int;
    pub type llogb = unsafe extern "C" fn(f64) -> core::ffi::c_long;
    pub type llogbf = unsafe extern "C" fn(f32) -> core::ffi::c_long;
    pub type ldexp = unsafe extern "C" fn(f64, core::ffi::c_int) -> f64;
    pub type ldexpf = unsafe extern "C" fn(f32, core::ffi::c_int) -> f32;
    pub type scalbn = unsafe extern "C" fn(f64, core::ffi::c_int) -> f64;
    pub type scalbnf = unsafe extern "C" fn(f32, core::ffi::c_int) -> f32;
    pub type scalbln = unsafe extern "C" fn(f64, core::ffi::c_long) -> f64;
    pub type scalblnf = unsafe extern "C" fn(f32, core::ffi::c_long) -> f32;
    pub type modf = unsafe extern "C" fn(f64, *mut f64) -> f64;
    pub type modff = unsafe extern "C" fn(f32, *mut f32) -> f32;
    pub type cbrt = unsafe extern "C" fn(f64) -> f64;
    pub type cbrtf = unsafe extern "C" fn(f32) -> f32;
    pub type fabs = unsafe extern "C" fn(f64) -> f64;
    pub type fabsf = unsafe extern "C" fn(f32) -> f32;
    pub type hypot = unsafe extern "C" fn(f64, f64) -> f64;
    pub type hypotf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type pow = unsafe extern "C" fn(f64, f64) -> f64;
    pub type powf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type powr = unsafe extern "C" fn(f64, f64) -> f64;
    pub type powrf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type rsqrt = unsafe extern "C" fn(f64) -> f64;
    pub type rsqrtf = unsafe extern "C" fn(f32) -> f32;
    pub type sqrt = unsafe extern "C" fn(f64) -> f64;
    pub type sqrtf = unsafe extern "C" fn(f32) -> f32;
    pub type compoundn = unsafe extern "C" fn(f64, core::ffi::c_longlong) -> f64;
    pub type compoundnf = unsafe extern "C" fn(f32, core::ffi::c_longlong) -> f32;
    pub type pown = unsafe extern "C" fn(f64, core::ffi::c_longlong) -> f64;
    pub type pownf = unsafe extern "C" fn(f32, core::ffi::c_longlong) -> f32;
    pub type rootn = unsafe extern "C" fn(f64, core::ffi::c_longlong) -> f64;
    pub type rootnf = unsafe extern "C" fn(f32, core::ffi::c_longlong) -> f32;
    pub type erf = unsafe extern "C" fn(f64) -> f64;
    pub type erff = unsafe extern "C" fn(f32) -> f32;
    pub type erfc = unsafe extern "C" fn(f64) -> f64;
    pub type erfcf = unsafe extern "C" fn(f32) -> f32;
    pub type lgamma = unsafe extern "C" fn(f64) -> f64;
    pub type lgammaf = unsafe extern "C" fn(f32) -> f32;
    pub type tgamma = unsafe extern "C" fn(f64) -> f64;
    pub type tgammaf = unsafe extern "C" fn(f32) -> f32;
    pub type ceil = unsafe extern "C" fn(f64) -> f64;
    pub type ceilf = unsafe extern "C" fn(f32) -> f32;
    pub type floor = unsafe extern "C" fn(f64) -> f64;
    pub type floorf = unsafe extern "C" fn(f32) -> f32;
    pub type nearbyint = unsafe extern "C" fn(f64) -> f64;
    pub type nearbyintf = unsafe extern "C" fn(f32) -> f32;
    pub type rint = unsafe extern "C" fn(f64) -> f64;
    pub type rintf = unsafe extern "C" fn(f32) -> f32;
    pub type round = unsafe extern "C" fn(f64) -> f64;
    pub type roundf = unsafe extern "C" fn(f32) -> f32;
    pub type roundeven = unsafe extern "C" fn(f64) -> f64;
    pub type roundevenf = unsafe extern "C" fn(f32) -> f32;
    pub type trunc = unsafe extern "C" fn(f64) -> f64;
    pub type truncf = unsafe extern "C" fn(f32) -> f32;
    pub type lrint = unsafe extern "C" fn(f64) -> core::ffi::c_long;
    pub type lrintf = unsafe extern "C" fn(f32) -> core::ffi::c_long;
    pub type llrint = unsafe extern "C" fn(f64) -> core::ffi::c_longlong;
    pub type llrintf = unsafe extern "C" fn(f32) -> core::ffi::c_longlong;
    pub type lround = unsafe extern "C" fn(f64) -> core::ffi::c_long;
    pub type lroundf = unsafe extern "C" fn(f32) -> core::ffi::c_long;
    pub type llround = unsafe extern "C" fn(f64) -> core::ffi::c_longlong;
    pub type llroundf = unsafe extern "C" fn(f32) -> core::ffi::c_longlong;
    pub type fromfp = unsafe extern "C" fn(f64, core::ffi::c_int, core::ffi::c_uint) -> f64;
    pub type fromfpf = unsafe extern "C" fn(f32, core::ffi::c_int, core::ffi::c_uint) -> f32;
    pub type ufromfp = unsafe extern "C" fn(f64, core::ffi::c_int, core::ffi::c_uint) -> f64;
    pub type ufromfpf = unsafe extern "C" fn(f32, core::ffi::c_int, core::ffi::c_uint) -> f32;
    pub type fromfpx = unsafe extern "C" fn(f64, core::ffi::c_int, core::ffi::c_uint) -> f64;
    pub type fromfpxf = unsafe extern "C" fn(f32, core::ffi::c_int, core::ffi::c_uint) -> f32;
    pub type ufromfpx = unsafe extern "C" fn(f64, core::ffi::c_int, core::ffi::c_uint) -> f64;
    pub type ufromfpxf = unsafe extern "C" fn(f32, core::ffi::c_int, core::ffi::c_uint) -> f32;
    pub type fmod = unsafe extern "C" fn(f64, f64) -> f64;
    pub type fmodf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type remainder = unsafe extern "C" fn(f64, f64) -> f64;
    pub type remainderf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type remquo = unsafe extern "C" fn(f64, f64, *mut core::ffi::c_int) -> f64;
    pub type remquof = unsafe extern "C" fn(f32, f32, *mut core::ffi::c_int) -> f32;
    pub type copysign = unsafe extern "C" fn(f64, f64) -> f64;
    pub type copysignf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type nextafter = unsafe extern "C" fn(f64, f64) -> f64;
    pub type nextafterf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type nextup = unsafe extern "C" fn(f64) -> f64;
    pub type nextupf = unsafe extern "C" fn(f32) -> f32;
    pub type nextdown = unsafe extern "C" fn(f64) -> f64;
    pub type nextdownf = unsafe extern "C" fn(f32) -> f32;
    pub type nan = unsafe extern "C" fn(*const core::ffi::c_char) -> f64;
    pub type nanf = unsafe extern "C" fn(*const core::ffi::c_char) -> f32;
    pub type canonicalize = unsafe extern "C" fn(*mut f64, *const f64) -> core::ffi::c_int;
    pub type canonicalizef = unsafe extern "C" fn(*mut f32, *const f32) -> core::ffi::c_int;
    pub type canonicalizel = unsafe extern "C" fn(*mut u128, *const u128) -> core::ffi::c_int;
    pub type getpayload = unsafe extern "C" fn(*const f64) -> f64;
    pub type getpayloadf = unsafe extern "C" fn(*const f32) -> f32;
    pub type setpayload = unsafe extern "C" fn(*mut f64, f64) -> core::ffi::c_int;
    pub type setpayloadf = unsafe extern "C" fn(*mut f32, f32) -> core::ffi::c_int;
    pub type setpayloadsig = unsafe extern "C" fn(*mut f64, f64) -> core::ffi::c_int;
    pub type setpayloadsigf = unsafe extern "C" fn(*mut f32, f32) -> core::ffi::c_int;
    pub type fdim = unsafe extern "C" fn(f64, f64) -> f64;
    pub type fdimf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type fmax = unsafe extern "C" fn(f64, f64) -> f64;
    pub type fmaxf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type fmin = unsafe extern "C" fn(f64, f64) -> f64;
    pub type fminf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type fmaximum = unsafe extern "C" fn(f64, f64) -> f64;
    pub type fmaximumf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type fminimum = unsafe extern "C" fn(f64, f64) -> f64;
    pub type fminimumf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type fmaximum_mag = unsafe extern "C" fn(f64, f64) -> f64;
    pub type fmaximum_magf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type fminimum_mag = unsafe extern "C" fn(f64, f64) -> f64;
    pub type fminimum_magf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type fmaximum_num = unsafe extern "C" fn(f64, f64) -> f64;
    pub type fmaximum_numf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type fminimum_num = unsafe extern "C" fn(f64, f64) -> f64;
    pub type fminimum_numf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type fmaximum_mag_num = unsafe extern "C" fn(f64, f64) -> f64;
    pub type fmaximum_mag_numf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type fminimum_mag_num = unsafe extern "C" fn(f64, f64) -> f64;
    pub type fminimum_mag_numf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type fma = unsafe extern "C" fn(f64, f64, f64) -> f64;
    pub type fmaf = unsafe extern "C" fn(f32, f32, f32) -> f32;
    pub type fadd = unsafe extern "C" fn(f64, f64) -> f32;
    pub type fsub = unsafe extern "C" fn(f64, f64) -> f32;
    pub type fmul = unsafe extern "C" fn(f64, f64) -> f32;
    pub type fdiv = unsafe extern "C" fn(f64, f64) -> f32;
    pub type ffma = unsafe extern "C" fn(f64, f64, f64) -> f32;
    pub type fsqrt = unsafe extern "C" fn(f64) -> f32;
    pub type totalorder = unsafe extern "C" fn(*const f64, *const f64) -> core::ffi::c_int;
    pub type totalorderf = unsafe extern "C" fn(*const f32, *const f32) -> core::ffi::c_int;
    pub type totalorderl = unsafe extern "C" fn(*const u128, *const u128) -> core::ffi::c_int;
    pub type totalordermag = unsafe extern "C" fn(*const f64, *const f64) -> core::ffi::c_int;
    pub type totalordermagf = unsafe extern "C" fn(*const f32, *const f32) -> core::ffi::c_int;
    pub type totalordermagl = unsafe extern "C" fn(*const u128, *const u128) -> core::ffi::c_int;
    pub type n_fpclassify = unsafe extern "C" fn(f64) -> core::ffi::c_int;
    pub type n_fpclassifyf = unsafe extern "C" fn(f32) -> core::ffi::c_int;
    pub type n_iscanonical = unsafe extern "C" fn(f64) -> core::ffi::c_int;
    pub type n_iscanonicalf = unsafe extern "C" fn(f32) -> core::ffi::c_int;
    pub type n_issignaling = unsafe extern "C" fn(f64) -> core::ffi::c_int;
    pub type n_issignalingf = unsafe extern "C" fn(f32) -> core::ffi::c_int;
    pub type n_signbit = unsafe extern "C" fn(f64) -> core::ffi::c_int;
    pub type n_signbitf = unsafe extern "C" fn(f32) -> core::ffi::c_int;
    pub type n_iseqsig = unsafe extern "C" fn(f64, f64) -> core::ffi::c_int;
    pub type n_iseqsigf = unsafe extern "C" fn(f32, f32) -> core::ffi::c_int;
    pub type n_fcompare = unsafe extern "C" fn(f64, f64) -> core::ffi::c_int;
    pub type n_fcomparef = unsafe extern "C" fn(f32, f32) -> core::ffi::c_int;
    pub type setjmp = unsafe extern "C" fn(*mut n_jump) -> core::ffi::c_int;
    pub type longjmp = unsafe extern "C" fn(*mut n_jump, core::ffi::c_int) -> !;
    pub type stdc_leading_zeros_uc = unsafe extern "C" fn(core::ffi::c_uchar) -> core::ffi::c_uint;
    pub type stdc_leading_zeros_us = unsafe extern "C" fn(core::ffi::c_ushort) -> core::ffi::c_uint;
    pub type stdc_leading_zeros_ui = unsafe extern "C" fn(core::ffi::c_uint) -> core::ffi::c_uint;
    pub type stdc_leading_zeros_ul = unsafe extern "C" fn(core::ffi::c_ulong) -> core::ffi::c_uint;
    pub type stdc_leading_zeros_ull = unsafe extern "C" fn(core::ffi::c_ulonglong) -> core::ffi::c_uint;
    pub type n_leading_zeros_u32 = unsafe extern "C" fn(u32) -> core::ffi::c_uint;
    pub type stdc_leading_ones_uc = unsafe extern "C" fn(core::ffi::c_uchar) -> core::ffi::c_uint;
    pub type stdc_leading_ones_us = unsafe extern "C" fn(core::ffi::c_ushort) -> core::ffi::c_uint;
    pub type stdc_leading_ones_ui = unsafe extern "C" fn(core::ffi::c_uint) -> core::ffi::c_uint;
    pub type stdc_leading_ones_ul = unsafe extern "C" fn(core::ffi::c_ulong) -> core::ffi::c_uint;
    pub type stdc_leading_ones_ull = unsafe extern "C" fn(core::ffi::c_ulonglong) -> core::ffi::c_uint;
    pub type n_leading_ones_u32 = unsafe extern "C" fn(u32) -> core::ffi::c_uint;
    pub type stdc_trailing_zeros_uc = unsafe extern "C" fn(core::ffi::c_uchar) -> core::ffi::c_uint;
    pub type stdc_trailing_zeros_us = unsafe extern "C" fn(core::ffi::c_ushort) -> core::ffi::c_uint;
    pub type stdc_trailing_zeros_ui = unsafe extern "C" fn(core::ffi::c_uint) -> core::ffi::c_uint;
    pub type stdc_trailing_zeros_ul = unsafe extern "C" fn(core::ffi::c_ulong) -> core::ffi::c_uint;
    pub type stdc_trailing_zeros_ull = unsafe extern "C" fn(core::ffi::c_ulonglong) -> core::ffi::c_uint;
    pub type n_trailing_zeros_u32 = unsafe extern "C" fn(u32) -> core::ffi::c_uint;
    pub type stdc_trailing_ones_uc = unsafe extern "C" fn(core::ffi::c_uchar) -> core::ffi::c_uint;
    pub type stdc_trailing_ones_us = unsafe extern "C" fn(core::ffi::c_ushort) -> core::ffi::c_uint;
    pub type stdc_trailing_ones_ui = unsafe extern "C" fn(core::ffi::c_uint) -> core::ffi::c_uint;
    pub type stdc_trailing_ones_ul = unsafe extern "C" fn(core::ffi::c_ulong) -> core::ffi::c_uint;
    pub type stdc_trailing_ones_ull = unsafe extern "C" fn(core::ffi::c_ulonglong) -> core::ffi::c_uint;
    pub type n_trailing_ones_u32 = unsafe extern "C" fn(u32) -> core::ffi::c_uint;
    pub type stdc_first_leading_zero_uc = unsafe extern "C" fn(core::ffi::c_uchar) -> core::ffi::c_uint;
    pub type stdc_first_leading_zero_us = unsafe extern "C" fn(core::ffi::c_ushort) -> core::ffi::c_uint;
    pub type stdc_first_leading_zero_ui = unsafe extern "C" fn(core::ffi::c_uint) -> core::ffi::c_uint;
    pub type stdc_first_leading_zero_ul = unsafe extern "C" fn(core::ffi::c_ulong) -> core::ffi::c_uint;
    pub type stdc_first_leading_zero_ull = unsafe extern "C" fn(core::ffi::c_ulonglong) -> core::ffi::c_uint;
    pub type n_first_leading_zero_u32 = unsafe extern "C" fn(u32) -> core::ffi::c_uint;
    pub type stdc_first_leading_one_uc = unsafe extern "C" fn(core::ffi::c_uchar) -> core::ffi::c_uint;
    pub type stdc_first_leading_one_us = unsafe extern "C" fn(core::ffi::c_ushort) -> core::ffi::c_uint;
    pub type stdc_first_leading_one_ui = unsafe extern "C" fn(core::ffi::c_uint) -> core::ffi::c_uint;
    pub type stdc_first_leading_one_ul = unsafe extern "C" fn(core::ffi::c_ulong) -> core::ffi::c_uint;
    pub type stdc_first_leading_one_ull = unsafe extern "C" fn(core::ffi::c_ulonglong) -> core::ffi::c_uint;
    pub type n_first_leading_one_u32 = unsafe extern "C" fn(u32) -> core::ffi::c_uint;
    pub type stdc_first_trailing_zero_uc = unsafe extern "C" fn(core::ffi::c_uchar) -> core::ffi::c_uint;
    pub type stdc_first_trailing_zero_us = unsafe extern "C" fn(core::ffi::c_ushort) -> core::ffi::c_uint;
    pub type stdc_first_trailing_zero_ui = unsafe extern "C" fn(core::ffi::c_uint) -> core::ffi::c_uint;
    pub type stdc_first_trailing_zero_ul = unsafe extern "C" fn(core::ffi::c_ulong) -> core::ffi::c_uint;
    pub type stdc_first_trailing_zero_ull = unsafe extern "C" fn(core::ffi::c_ulonglong) -> core::ffi::c_uint;
    pub type n_first_trailing_zero_u32 = unsafe extern "C" fn(u32) -> core::ffi::c_uint;
    pub type stdc_first_trailing_one_uc = unsafe extern "C" fn(core::ffi::c_uchar) -> core::ffi::c_uint;
    pub type stdc_first_trailing_one_us = unsafe extern "C" fn(core::ffi::c_ushort) -> core::ffi::c_uint;
    pub type stdc_first_trailing_one_ui = unsafe extern "C" fn(core::ffi::c_uint) -> core::ffi::c_uint;
    pub type stdc_first_trailing_one_ul = unsafe extern "C" fn(core::ffi::c_ulong) -> core::ffi::c_uint;
    pub type stdc_first_trailing_one_ull = unsafe extern "C" fn(core::ffi::c_ulonglong) -> core::ffi::c_uint;
    pub type n_first_trailing_one_u32 = unsafe extern "C" fn(u32) -> core::ffi::c_uint;
    pub type stdc_count_zeros_uc = unsafe extern "C" fn(core::ffi::c_uchar) -> core::ffi::c_uint;
    pub type stdc_count_zeros_us = unsafe extern "C" fn(core::ffi::c_ushort) -> core::ffi::c_uint;
    pub type stdc_count_zeros_ui = unsafe extern "C" fn(core::ffi::c_uint) -> core::ffi::c_uint;
    pub type stdc_count_zeros_ul = unsafe extern "C" fn(core::ffi::c_ulong) -> core::ffi::c_uint;
    pub type stdc_count_zeros_ull = unsafe extern "C" fn(core::ffi::c_ulonglong) -> core::ffi::c_uint;
    pub type n_count_zeros_u32 = unsafe extern "C" fn(u32) -> core::ffi::c_uint;
    pub type stdc_count_ones_uc = unsafe extern "C" fn(core::ffi::c_uchar) -> core::ffi::c_uint;
    pub type stdc_count_ones_us = unsafe extern "C" fn(core::ffi::c_ushort) -> core::ffi::c_uint;
    pub type stdc_count_ones_ui = unsafe extern "C" fn(core::ffi::c_uint) -> core::ffi::c_uint;
    pub type stdc_count_ones_ul = unsafe extern "C" fn(core::ffi::c_ulong) -> core::ffi::c_uint;
    pub type stdc_count_ones_ull = unsafe extern "C" fn(core::ffi::c_ulonglong) -> core::ffi::c_uint;
    pub type n_count_ones_u32 = unsafe extern "C" fn(u32) -> core::ffi::c_uint;
    pub type stdc_has_single_bit_uc = unsafe extern "C" fn(core::ffi::c_uchar) -> bool;
    pub type stdc_has_single_bit_us = unsafe extern "C" fn(core::ffi::c_ushort) -> bool;
    pub type stdc_has_single_bit_ui = unsafe extern "C" fn(core::ffi::c_uint) -> bool;
    pub type stdc_has_single_bit_ul = unsafe extern "C" fn(core::ffi::c_ulong) -> bool;
    pub type stdc_has_single_bit_ull = unsafe extern "C" fn(core::ffi::c_ulonglong) -> bool;
    pub type n_has_single_bit_u32 = unsafe extern "C" fn(u32) -> bool;
    pub type stdc_bit_width_uc = unsafe extern "C" fn(core::ffi::c_uchar) -> core::ffi::c_uint;
    pub type stdc_bit_width_us = unsafe extern "C" fn(core::ffi::c_ushort) -> core::ffi::c_uint;
    pub type stdc_bit_width_ui = unsafe extern "C" fn(core::ffi::c_uint) -> core::ffi::c_uint;
    pub type stdc_bit_width_ul = unsafe extern "C" fn(core::ffi::c_ulong) -> core::ffi::c_uint;
    pub type stdc_bit_width_ull = unsafe extern "C" fn(core::ffi::c_ulonglong) -> core::ffi::c_uint;
    pub type n_bit_width_u32 = unsafe extern "C" fn(u32) -> core::ffi::c_uint;
    pub type stdc_bit_floor_uc = unsafe extern "C" fn(core::ffi::c_uchar) -> core::ffi::c_uchar;
    pub type stdc_bit_floor_us = unsafe extern "C" fn(core::ffi::c_ushort) -> core::ffi::c_ushort;
    pub type stdc_bit_floor_ui = unsafe extern "C" fn(core::ffi::c_uint) -> core::ffi::c_uint;
    pub type stdc_bit_floor_ul = unsafe extern "C" fn(core::ffi::c_ulong) -> core::ffi::c_ulong;
    pub type stdc_bit_floor_ull = unsafe extern "C" fn(core::ffi::c_ulonglong) -> core::ffi::c_ulonglong;
    pub type n_bit_floor_u32 = unsafe extern "C" fn(u32) -> u32;
    pub type stdc_bit_ceil_uc = unsafe extern "C" fn(core::ffi::c_uchar) -> core::ffi::c_uchar;
    pub type stdc_bit_ceil_us = unsafe extern "C" fn(core::ffi::c_ushort) -> core::ffi::c_ushort;
    pub type stdc_bit_ceil_ui = unsafe extern "C" fn(core::ffi::c_uint) -> core::ffi::c_uint;
    pub type stdc_bit_ceil_ul = unsafe extern "C" fn(core::ffi::c_ulong) -> core::ffi::c_ulong;
    pub type stdc_bit_ceil_ull = unsafe extern "C" fn(core::ffi::c_ulonglong) -> core::ffi::c_ulonglong;
    pub type n_bit_ceil_u32 = unsafe extern "C" fn(u32) -> u32;
    pub type n_stream_open = unsafe extern "C" fn(n_handle, *const core::ffi::c_char, *mut *mut FILE) -> n_result;
    pub type n_stream_handle = unsafe extern "C" fn(*mut FILE) -> n_handle;
    pub type n_stream_error = unsafe extern "C" fn(*mut FILE) -> n_result;
    pub type remove = unsafe extern "C" fn(*const core::ffi::c_char) -> core::ffi::c_int;
    pub type rename = unsafe extern "C" fn(*const core::ffi::c_char, *const core::ffi::c_char) -> core::ffi::c_int;
    pub type tmpfile = unsafe extern "C" fn() -> *mut FILE;
    pub type fclose = unsafe extern "C" fn(*mut FILE) -> core::ffi::c_int;
    pub type fflush = unsafe extern "C" fn(*mut FILE) -> core::ffi::c_int;
    pub type fopen = unsafe extern "C" fn(*const core::ffi::c_char, *const core::ffi::c_char) -> *mut FILE;
    pub type freopen = unsafe extern "C" fn(*const core::ffi::c_char, *const core::ffi::c_char, *mut FILE) -> *mut FILE;
    pub type setbuf = unsafe extern "C" fn(*mut FILE, *mut core::ffi::c_char);
    pub type setvbuf = unsafe extern "C" fn(*mut FILE, *mut core::ffi::c_char, core::ffi::c_int, usize) -> core::ffi::c_int;
    pub type fprintf = unsafe extern "C" fn(*mut FILE, *const core::ffi::c_char, ...) -> core::ffi::c_int;
    pub type fscanf = unsafe extern "C" fn(*mut FILE, *const core::ffi::c_char, ...) -> core::ffi::c_int;
    pub type snprintf = unsafe extern "C" fn(*mut core::ffi::c_char, usize, *const core::ffi::c_char, ...) -> core::ffi::c_int;
    pub type sprintf = unsafe extern "C" fn(*mut core::ffi::c_char, *const core::ffi::c_char, ...) -> core::ffi::c_int;
    pub type sscanf = unsafe extern "C" fn(*const core::ffi::c_char, *const core::ffi::c_char, ...) -> core::ffi::c_int;
    pub type vfprintf = unsafe extern "C" fn(*mut FILE, *const core::ffi::c_char, va_list) -> core::ffi::c_int;
    pub type vfscanf = unsafe extern "C" fn(*mut FILE, *const core::ffi::c_char, va_list) -> core::ffi::c_int;
    pub type vsnprintf = unsafe extern "C" fn(*mut core::ffi::c_char, usize, *const core::ffi::c_char, va_list) -> core::ffi::c_int;
    pub type vsprintf = unsafe extern "C" fn(*mut core::ffi::c_char, *const core::ffi::c_char, va_list) -> core::ffi::c_int;
    pub type vsscanf = unsafe extern "C" fn(*const core::ffi::c_char, *const core::ffi::c_char, va_list) -> core::ffi::c_int;
    pub type fgetc = unsafe extern "C" fn(*mut FILE) -> core::ffi::c_int;
    pub type fgets = unsafe extern "C" fn(*mut core::ffi::c_char, core::ffi::c_int, *mut FILE) -> *mut core::ffi::c_char;
    pub type fputc = unsafe extern "C" fn(core::ffi::c_int, *mut FILE) -> core::ffi::c_int;
    pub type fputs = unsafe extern "C" fn(*const core::ffi::c_char, *mut FILE) -> core::ffi::c_int;
    pub type getc = unsafe extern "C" fn(*mut FILE) -> core::ffi::c_int;
    pub type putc = unsafe extern "C" fn(core::ffi::c_int, *mut FILE) -> core::ffi::c_int;
    pub type ungetc = unsafe extern "C" fn(core::ffi::c_int, *mut FILE) -> core::ffi::c_int;
    pub type fread = unsafe extern "C" fn(*mut core::ffi::c_void, usize, usize, *mut FILE) -> usize;
    pub type fwrite = unsafe extern "C" fn(*const core::ffi::c_void, usize, usize, *mut FILE) -> usize;
    pub type fgetpos = unsafe extern "C" fn(*mut FILE, *mut fpos_t) -> core::ffi::c_int;
    pub type fseek = unsafe extern "C" fn(*mut FILE, core::ffi::c_long, core::ffi::c_int) -> core::ffi::c_int;
    pub type fsetpos = unsafe extern "C" fn(*mut FILE, *const fpos_t) -> core::ffi::c_int;
    pub type ftell = unsafe extern "C" fn(*mut FILE) -> core::ffi::c_long;
    pub type rewind = unsafe extern "C" fn(*mut FILE);
    pub type clearerr = unsafe extern "C" fn(*mut FILE);
    pub type feof = unsafe extern "C" fn(*mut FILE) -> core::ffi::c_int;
    pub type ferror = unsafe extern "C" fn(*mut FILE) -> core::ffi::c_int;
    pub type atof = unsafe extern "C" fn(*const core::ffi::c_char) -> f64;
    pub type atoi = unsafe extern "C" fn(*const core::ffi::c_char) -> core::ffi::c_int;
    pub type atol = unsafe extern "C" fn(*const core::ffi::c_char) -> core::ffi::c_long;
    pub type atoll = unsafe extern "C" fn(*const core::ffi::c_char) -> core::ffi::c_longlong;
    pub type strfromd = unsafe extern "C" fn(*mut core::ffi::c_char, usize, *const core::ffi::c_char, f64) -> core::ffi::c_int;
    pub type strfromf = unsafe extern "C" fn(*mut core::ffi::c_char, usize, *const core::ffi::c_char, f32) -> core::ffi::c_int;
    pub type strtod = unsafe extern "C" fn(*const core::ffi::c_char, *mut *mut core::ffi::c_char) -> f64;
    pub type strtof = unsafe extern "C" fn(*const core::ffi::c_char, *mut *mut core::ffi::c_char) -> f32;
    pub type strtol = unsafe extern "C" fn(*const core::ffi::c_char, *mut *mut core::ffi::c_char, core::ffi::c_int) -> core::ffi::c_long;
    pub type strtoll = unsafe extern "C" fn(*const core::ffi::c_char, *mut *mut core::ffi::c_char, core::ffi::c_int) -> core::ffi::c_longlong;
    pub type strtoul = unsafe extern "C" fn(*const core::ffi::c_char, *mut *mut core::ffi::c_char, core::ffi::c_int) -> core::ffi::c_ulong;
    pub type strtoull = unsafe extern "C" fn(*const core::ffi::c_char, *mut *mut core::ffi::c_char, core::ffi::c_int) -> core::ffi::c_ulonglong;
    pub type rand = unsafe extern "C" fn() -> core::ffi::c_int;
    pub type srand = unsafe extern "C" fn(core::ffi::c_uint);
    pub type aligned_alloc = unsafe extern "C" fn(usize, usize) -> *mut core::ffi::c_void;
    pub type calloc = unsafe extern "C" fn(usize, usize) -> *mut core::ffi::c_void;
    pub type free = unsafe extern "C" fn(*mut core::ffi::c_void);
    pub type free_sized = unsafe extern "C" fn(*mut core::ffi::c_void, usize);
    pub type free_aligned_sized = unsafe extern "C" fn(*mut core::ffi::c_void, usize, usize);
    pub type malloc = unsafe extern "C" fn(usize) -> *mut core::ffi::c_void;
    pub type realloc = unsafe extern "C" fn(*mut core::ffi::c_void, usize) -> *mut core::ffi::c_void;
    pub type memalignment = unsafe extern "C" fn(*const core::ffi::c_void) -> usize;
    pub type abort = unsafe extern "C" fn() -> !;
    pub type atexit = unsafe extern "C" fn(::core::option::Option<unsafe extern "C" fn()>) -> core::ffi::c_int;
    pub type at_quick_exit = unsafe extern "C" fn(::core::option::Option<unsafe extern "C" fn()>) -> core::ffi::c_int;
    pub type exit = unsafe extern "C" fn(core::ffi::c_int) -> !;
    pub type _Exit = unsafe extern "C" fn(core::ffi::c_int) -> !;
    pub type quick_exit = unsafe extern "C" fn(core::ffi::c_int) -> !;
    pub type bsearch = unsafe extern "C" fn(*const core::ffi::c_void, *const core::ffi::c_void, usize, usize, ::core::option::Option<unsafe extern "C" fn(*const core::ffi::c_void, *const core::ffi::c_void) -> core::ffi::c_int>) -> *mut core::ffi::c_void;
    pub type qsort = unsafe extern "C" fn(*mut core::ffi::c_void, usize, usize, ::core::option::Option<unsafe extern "C" fn(*const core::ffi::c_void, *const core::ffi::c_void) -> core::ffi::c_int>);
    pub type getenv = unsafe extern "C" fn(*const core::ffi::c_char) -> *mut core::ffi::c_char;
    pub type system = unsafe extern "C" fn(*const core::ffi::c_char) -> core::ffi::c_int;
    pub type abs = unsafe extern "C" fn(core::ffi::c_int) -> core::ffi::c_int;
    pub type labs = unsafe extern "C" fn(core::ffi::c_long) -> core::ffi::c_long;
    pub type llabs = unsafe extern "C" fn(core::ffi::c_longlong) -> core::ffi::c_longlong;
    pub type div = unsafe extern "C" fn(core::ffi::c_int, core::ffi::c_int) -> div_t;
    pub type ldiv = unsafe extern "C" fn(core::ffi::c_long, core::ffi::c_long) -> ldiv_t;
    pub type lldiv = unsafe extern "C" fn(core::ffi::c_longlong, core::ffi::c_longlong) -> lldiv_t;
    pub type mblen = unsafe extern "C" fn(*const core::ffi::c_char, usize) -> core::ffi::c_int;
    pub type mbtowc = unsafe extern "C" fn(*mut wchar_t, *const core::ffi::c_char, usize) -> core::ffi::c_int;
    pub type wctomb = unsafe extern "C" fn(*mut core::ffi::c_char, wchar_t) -> core::ffi::c_int;
    pub type mbstowcs = unsafe extern "C" fn(*mut wchar_t, *const core::ffi::c_char, usize) -> usize;
    pub type wcstombs = unsafe extern "C" fn(*mut core::ffi::c_char, *const wchar_t, usize) -> usize;
    pub type memcpy = unsafe extern "C" fn(*mut core::ffi::c_void, *const core::ffi::c_void, usize) -> *mut core::ffi::c_void;
    pub type memmove = unsafe extern "C" fn(*mut core::ffi::c_void, *const core::ffi::c_void, usize) -> *mut core::ffi::c_void;
    pub type memccpy = unsafe extern "C" fn(*mut core::ffi::c_void, *const core::ffi::c_void, core::ffi::c_int, usize) -> *mut core::ffi::c_void;
    pub type strcpy = unsafe extern "C" fn(*mut core::ffi::c_char, *const core::ffi::c_char) -> *mut core::ffi::c_char;
    pub type strncpy = unsafe extern "C" fn(*mut core::ffi::c_char, *const core::ffi::c_char, usize) -> *mut core::ffi::c_char;
    pub type strdup = unsafe extern "C" fn(*const core::ffi::c_char) -> *mut core::ffi::c_char;
    pub type strndup = unsafe extern "C" fn(*const core::ffi::c_char, usize) -> *mut core::ffi::c_char;
    pub type strcat = unsafe extern "C" fn(*mut core::ffi::c_char, *const core::ffi::c_char) -> *mut core::ffi::c_char;
    pub type strncat = unsafe extern "C" fn(*mut core::ffi::c_char, *const core::ffi::c_char, usize) -> *mut core::ffi::c_char;
    pub type memcmp = unsafe extern "C" fn(*const core::ffi::c_void, *const core::ffi::c_void, usize) -> core::ffi::c_int;
    pub type strcmp = unsafe extern "C" fn(*const core::ffi::c_char, *const core::ffi::c_char) -> core::ffi::c_int;
    pub type strncmp = unsafe extern "C" fn(*const core::ffi::c_char, *const core::ffi::c_char, usize) -> core::ffi::c_int;
    pub type strcoll = unsafe extern "C" fn(*const core::ffi::c_char, *const core::ffi::c_char) -> core::ffi::c_int;
    pub type strxfrm = unsafe extern "C" fn(*mut core::ffi::c_char, *const core::ffi::c_char, usize) -> usize;
    pub type memchr = unsafe extern "C" fn(*const core::ffi::c_void, core::ffi::c_int, usize) -> *mut core::ffi::c_void;
    pub type strchr = unsafe extern "C" fn(*const core::ffi::c_char, core::ffi::c_int) -> *mut core::ffi::c_char;
    pub type strcspn = unsafe extern "C" fn(*const core::ffi::c_char, *const core::ffi::c_char) -> usize;
    pub type strpbrk = unsafe extern "C" fn(*const core::ffi::c_char, *const core::ffi::c_char) -> *mut core::ffi::c_char;
    pub type strrchr = unsafe extern "C" fn(*const core::ffi::c_char, core::ffi::c_int) -> *mut core::ffi::c_char;
    pub type strspn = unsafe extern "C" fn(*const core::ffi::c_char, *const core::ffi::c_char) -> usize;
    pub type strstr = unsafe extern "C" fn(*const core::ffi::c_char, *const core::ffi::c_char) -> *mut core::ffi::c_char;
    pub type strtok = unsafe extern "C" fn(*mut core::ffi::c_char, *const core::ffi::c_char) -> *mut core::ffi::c_char;
    pub type memset = unsafe extern "C" fn(*mut core::ffi::c_void, core::ffi::c_int, usize) -> *mut core::ffi::c_void;
    pub type memset_explicit = unsafe extern "C" fn(*mut core::ffi::c_void, core::ffi::c_int, usize) -> *mut core::ffi::c_void;
    pub type strlen = unsafe extern "C" fn(*const core::ffi::c_char) -> usize;
    pub type strerror = unsafe extern "C" fn(core::ffi::c_int) -> *mut core::ffi::c_char;
    pub type cnd_broadcast = unsafe extern "C" fn(*mut cnd_t) -> core::ffi::c_int;
    pub type cnd_destroy = unsafe extern "C" fn(*mut cnd_t);
    pub type cnd_init = unsafe extern "C" fn(*mut cnd_t) -> core::ffi::c_int;
    pub type cnd_signal = unsafe extern "C" fn(*mut cnd_t) -> core::ffi::c_int;
    pub type cnd_timedwait = unsafe extern "C" fn(*mut cnd_t, *mut mtx_t, *const timespec) -> core::ffi::c_int;
    pub type cnd_wait = unsafe extern "C" fn(*mut cnd_t, *mut mtx_t) -> core::ffi::c_int;
    pub type mtx_destroy = unsafe extern "C" fn(*mut mtx_t);
    pub type mtx_init = unsafe extern "C" fn(*mut mtx_t, core::ffi::c_int) -> core::ffi::c_int;
    pub type mtx_lock = unsafe extern "C" fn(*mut mtx_t) -> core::ffi::c_int;
    pub type mtx_timedlock = unsafe extern "C" fn(*mut mtx_t, *const timespec) -> core::ffi::c_int;
    pub type mtx_trylock = unsafe extern "C" fn(*mut mtx_t) -> core::ffi::c_int;
    pub type mtx_unlock = unsafe extern "C" fn(*mut mtx_t) -> core::ffi::c_int;
    pub type thrd_create = unsafe extern "C" fn(*mut thrd_t, thrd_start_t, *mut core::ffi::c_void) -> core::ffi::c_int;
    pub type thrd_current = unsafe extern "C" fn() -> thrd_t;
    pub type thrd_detach = unsafe extern "C" fn(thrd_t) -> core::ffi::c_int;
    pub type thrd_equal = unsafe extern "C" fn(thrd_t, thrd_t) -> core::ffi::c_int;
    pub type thrd_exit = unsafe extern "C" fn(core::ffi::c_int) -> !;
    pub type thrd_join = unsafe extern "C" fn(thrd_t, *mut core::ffi::c_int) -> core::ffi::c_int;
    pub type thrd_sleep = unsafe extern "C" fn(*const timespec, *mut timespec) -> core::ffi::c_int;
    pub type thrd_yield = unsafe extern "C" fn();
    pub type tss_create = unsafe extern "C" fn(*mut tss_t, tss_dtor_t) -> core::ffi::c_int;
    pub type tss_delete = unsafe extern "C" fn(tss_t);
    pub type tss_get = unsafe extern "C" fn(tss_t) -> *mut core::ffi::c_void;
    pub type tss_set = unsafe extern "C" fn(tss_t, *mut core::ffi::c_void) -> core::ffi::c_int;
    pub type clock = unsafe extern "C" fn() -> clock_t;
    pub type difftime = unsafe extern "C" fn(time_t, time_t) -> f64;
    pub type mktime = unsafe extern "C" fn(*mut tm) -> time_t;
    pub type timegm = unsafe extern "C" fn(*mut tm) -> time_t;
    pub type time = unsafe extern "C" fn(*mut time_t) -> time_t;
    pub type timespec_get = unsafe extern "C" fn(*mut timespec, core::ffi::c_int) -> core::ffi::c_int;
    pub type timespec_getres = unsafe extern "C" fn(*mut timespec, core::ffi::c_int) -> core::ffi::c_int;
    pub type asctime = unsafe extern "C" fn(*const tm) -> *mut core::ffi::c_char;
    pub type ctime = unsafe extern "C" fn(*const time_t) -> *mut core::ffi::c_char;
    pub type gmtime = unsafe extern "C" fn(*const time_t) -> *mut tm;
    pub type gmtime_r = unsafe extern "C" fn(*const time_t, *mut tm) -> *mut tm;
    pub type localtime = unsafe extern "C" fn(*const time_t) -> *mut tm;
    pub type localtime_r = unsafe extern "C" fn(*const time_t, *mut tm) -> *mut tm;
    pub type strftime = unsafe extern "C" fn(*mut core::ffi::c_char, usize, *const core::ffi::c_char, *const tm) -> usize;
    pub type mbrtoc8 = unsafe extern "C" fn(*mut char8_t, *const core::ffi::c_char, usize, *mut mbstate_t) -> usize;
    pub type c8rtomb = unsafe extern "C" fn(*mut core::ffi::c_char, char8_t, *mut mbstate_t) -> usize;
    pub type mbrtoc16 = unsafe extern "C" fn(*mut char16_t, *const core::ffi::c_char, usize, *mut mbstate_t) -> usize;
    pub type c16rtomb = unsafe extern "C" fn(*mut core::ffi::c_char, char16_t, *mut mbstate_t) -> usize;
    pub type mbrtoc32 = unsafe extern "C" fn(*mut char32_t, *const core::ffi::c_char, usize, *mut mbstate_t) -> usize;
    pub type c32rtomb = unsafe extern "C" fn(*mut core::ffi::c_char, char32_t, *mut mbstate_t) -> usize;
    pub type fwprintf = unsafe extern "C" fn(*mut FILE, *const wchar_t, ...) -> core::ffi::c_int;
    pub type fwscanf = unsafe extern "C" fn(*mut FILE, *const wchar_t, ...) -> core::ffi::c_int;
    pub type swprintf = unsafe extern "C" fn(*mut wchar_t, usize, *const wchar_t, ...) -> core::ffi::c_int;
    pub type swscanf = unsafe extern "C" fn(*const wchar_t, *const wchar_t, ...) -> core::ffi::c_int;
    pub type vfwprintf = unsafe extern "C" fn(*mut FILE, *const wchar_t, va_list) -> core::ffi::c_int;
    pub type vfwscanf = unsafe extern "C" fn(*mut FILE, *const wchar_t, va_list) -> core::ffi::c_int;
    pub type vswprintf = unsafe extern "C" fn(*mut wchar_t, usize, *const wchar_t, va_list) -> core::ffi::c_int;
    pub type vswscanf = unsafe extern "C" fn(*const wchar_t, *const wchar_t, va_list) -> core::ffi::c_int;
    pub type fgetwc = unsafe extern "C" fn(*mut FILE) -> wint_t;
    pub type fgetws = unsafe extern "C" fn(*mut wchar_t, core::ffi::c_int, *mut FILE) -> *mut wchar_t;
    pub type fputwc = unsafe extern "C" fn(wchar_t, *mut FILE) -> wint_t;
    pub type fputws = unsafe extern "C" fn(*const wchar_t, *mut FILE) -> core::ffi::c_int;
    pub type fwide = unsafe extern "C" fn(*mut FILE, core::ffi::c_int) -> core::ffi::c_int;
    pub type getwc = unsafe extern "C" fn(*mut FILE) -> wint_t;
    pub type putwc = unsafe extern "C" fn(wchar_t, *mut FILE) -> wint_t;
    pub type ungetwc = unsafe extern "C" fn(wint_t, *mut FILE) -> wint_t;
    pub type wcstod = unsafe extern "C" fn(*const wchar_t, *mut *mut wchar_t) -> f64;
    pub type wcstof = unsafe extern "C" fn(*const wchar_t, *mut *mut wchar_t) -> f32;
    pub type wcstol = unsafe extern "C" fn(*const wchar_t, *mut *mut wchar_t, core::ffi::c_int) -> core::ffi::c_long;
    pub type wcstoll = unsafe extern "C" fn(*const wchar_t, *mut *mut wchar_t, core::ffi::c_int) -> core::ffi::c_longlong;
    pub type wcstoul = unsafe extern "C" fn(*const wchar_t, *mut *mut wchar_t, core::ffi::c_int) -> core::ffi::c_ulong;
    pub type wcstoull = unsafe extern "C" fn(*const wchar_t, *mut *mut wchar_t, core::ffi::c_int) -> core::ffi::c_ulonglong;
    pub type wcscpy = unsafe extern "C" fn(*mut wchar_t, *const wchar_t) -> *mut wchar_t;
    pub type wcsncpy = unsafe extern "C" fn(*mut wchar_t, *const wchar_t, usize) -> *mut wchar_t;
    pub type wmemcpy = unsafe extern "C" fn(*mut wchar_t, *const wchar_t, usize) -> *mut wchar_t;
    pub type wmemmove = unsafe extern "C" fn(*mut wchar_t, *const wchar_t, usize) -> *mut wchar_t;
    pub type wcscat = unsafe extern "C" fn(*mut wchar_t, *const wchar_t) -> *mut wchar_t;
    pub type wcsncat = unsafe extern "C" fn(*mut wchar_t, *const wchar_t, usize) -> *mut wchar_t;
    pub type wcscmp = unsafe extern "C" fn(*const wchar_t, *const wchar_t) -> core::ffi::c_int;
    pub type wcsncmp = unsafe extern "C" fn(*const wchar_t, *const wchar_t, usize) -> core::ffi::c_int;
    pub type wcscoll = unsafe extern "C" fn(*const wchar_t, *const wchar_t) -> core::ffi::c_int;
    pub type wcsxfrm = unsafe extern "C" fn(*mut wchar_t, *const wchar_t, usize) -> usize;
    pub type wmemcmp = unsafe extern "C" fn(*const wchar_t, *const wchar_t, usize) -> core::ffi::c_int;
    pub type wcschr = unsafe extern "C" fn(*const wchar_t, wchar_t) -> *mut wchar_t;
    pub type wcscspn = unsafe extern "C" fn(*const wchar_t, *const wchar_t) -> usize;
    pub type wcspbrk = unsafe extern "C" fn(*const wchar_t, *const wchar_t) -> *mut wchar_t;
    pub type wcsrchr = unsafe extern "C" fn(*const wchar_t, wchar_t) -> *mut wchar_t;
    pub type wcsspn = unsafe extern "C" fn(*const wchar_t, *const wchar_t) -> usize;
    pub type wcsstr = unsafe extern "C" fn(*const wchar_t, *const wchar_t) -> *mut wchar_t;
    pub type wcstok = unsafe extern "C" fn(*mut wchar_t, *const wchar_t, *mut *mut wchar_t) -> *mut wchar_t;
    pub type wmemchr = unsafe extern "C" fn(*const wchar_t, wchar_t, usize) -> *mut wchar_t;
    pub type wcslen = unsafe extern "C" fn(*const wchar_t) -> usize;
    pub type wmemset = unsafe extern "C" fn(*mut wchar_t, wchar_t, usize) -> *mut wchar_t;
    pub type wcsftime = unsafe extern "C" fn(*mut wchar_t, usize, *const wchar_t, *const tm) -> usize;
    pub type btowc = unsafe extern "C" fn(core::ffi::c_int) -> wint_t;
    pub type wctob = unsafe extern "C" fn(wint_t) -> core::ffi::c_int;
    pub type mbsinit = unsafe extern "C" fn(*const mbstate_t) -> core::ffi::c_int;
    pub type mbrlen = unsafe extern "C" fn(*const core::ffi::c_char, usize, *mut mbstate_t) -> usize;
    pub type mbrtowc = unsafe extern "C" fn(*mut wchar_t, *const core::ffi::c_char, usize, *mut mbstate_t) -> usize;
    pub type wcrtomb = unsafe extern "C" fn(*mut core::ffi::c_char, wchar_t, *mut mbstate_t) -> usize;
    pub type mbsrtowcs = unsafe extern "C" fn(*mut wchar_t, *mut *const core::ffi::c_char, usize, *mut mbstate_t) -> usize;
    pub type wcsrtombs = unsafe extern "C" fn(*mut core::ffi::c_char, *mut *const wchar_t, usize, *mut mbstate_t) -> usize;
    pub type iswalnum = unsafe extern "C" fn(wint_t) -> core::ffi::c_int;
    pub type iswalpha = unsafe extern "C" fn(wint_t) -> core::ffi::c_int;
    pub type iswblank = unsafe extern "C" fn(wint_t) -> core::ffi::c_int;
    pub type iswcntrl = unsafe extern "C" fn(wint_t) -> core::ffi::c_int;
    pub type iswdigit = unsafe extern "C" fn(wint_t) -> core::ffi::c_int;
    pub type iswgraph = unsafe extern "C" fn(wint_t) -> core::ffi::c_int;
    pub type iswlower = unsafe extern "C" fn(wint_t) -> core::ffi::c_int;
    pub type iswprint = unsafe extern "C" fn(wint_t) -> core::ffi::c_int;
    pub type iswpunct = unsafe extern "C" fn(wint_t) -> core::ffi::c_int;
    pub type iswspace = unsafe extern "C" fn(wint_t) -> core::ffi::c_int;
    pub type iswupper = unsafe extern "C" fn(wint_t) -> core::ffi::c_int;
    pub type iswxdigit = unsafe extern "C" fn(wint_t) -> core::ffi::c_int;
    pub type iswctype = unsafe extern "C" fn(wint_t, wctype_t) -> core::ffi::c_int;
    pub type wctype = unsafe extern "C" fn(*const core::ffi::c_char) -> wctype_t;
    pub type towlower = unsafe extern "C" fn(wint_t) -> wint_t;
    pub type towupper = unsafe extern "C" fn(wint_t) -> wint_t;
    pub type towctrans = unsafe extern "C" fn(wint_t, wctrans_t) -> wint_t;
    pub type wctrans = unsafe extern "C" fn(*const core::ffi::c_char) -> wctrans_t;
}
// 結ばない関数（long double は Rust に型が無い）：acoshl, acosl, acospil, asinhl, asinl, asinpil, atan2l, atan2pil, atanhl, atanl, atanpil, cbrtl, ceill, compoundnl, copysignl, coshl, cosl, cospil, daddl, ddivl, dfmal, dmull, dsqrtl, dsubl, erfcl, erfl, exp10l, exp10m1l, exp2l, exp2m1l, expl, expm1l, fabsl, faddl, fdiml, fdivl, ffmal, floorl, fmal, fmaximum_mag_numl, fmaximum_magl, fmaximum_numl, fmaximuml, fmaxl, fminimum_mag_numl, fminimum_magl, fminimum_numl, fminimuml, fminl, fmodl, fmull, frexpl, fromfpl, fromfpxl, fsqrtl, fsubl, getpayloadl, hypotl, ilogbl, ldexpl, lgammal, llogbl, llrintl, llroundl, log10l, log10p1l, log1pl, log2l, log2p1l, logbl, logl, logp1l, lrintl, lroundl, modfl, nanl, nearbyintl, nextafterl, nextdownl, nexttoward, nexttowardf, nexttowardl, nextupl, powl, pownl, powrl, remainderl, remquol, rintl, rootnl, roundevenl, roundl, rsqrtl, scalblnl, scalbnl, setpayloadl, setpayloadsigl, sinhl, sinl, sinpil, sqrtl, strfroml, strtold, tanhl, tanl, tanpil, tgammal, truncl, ufromfpl, ufromfpxl, wcstold
