// ports/rust/build.py libc（scripts/rustbind.py）が C ライブラリーの見出しから作る。手で直さない。
use crate::prelude::*;

pub const KABI_PAGE_KEYBOARD: u32 = 7;
pub const KABI_PAGE_CONSUMER: u32 = 12;
pub const KABI_MOD_SHIFT: u32 = 1;
pub const KABI_MOD_CTRL: u32 = 2;
pub const KABI_MOD_ALT: u32 = 4;
pub const KABI_MOD_SUPER: u32 = 8;
pub const KABI_MOD_CAPS: u32 = 16;
pub const KABI_MOD_RIGHT_ALT: u32 = 32;
pub const KABI_MOD_NUM: u32 = 64;
pub const KABI_MOD_SCROLL: u32 = 128;
pub const KABI_MOD_APP_MASK: u32 = 15;
pub const KABI_BUTTON_LEFT: u32 = 1;
pub const KABI_BUTTON_RIGHT: u32 = 2;
pub const KABI_BUTTON_MIDDLE: u32 = 4;
pub const KABI_BUTTON_BACK: u32 = 8;
pub const KABI_BUTTON_FORWARD: u32 = 16;
pub const KABI_WHEEL_DETENT: u32 = 120;
pub const KABI_INPUT_ABS_MAX: u32 = 65535;
pub const KABI_PRESSURE_MAX: u32 = 65535;
pub const KABI_INPUT_KEYBOARD: u32 = 1;
pub const KABI_INPUT_POINTER: u32 = 2;
pub const KABI_INPUT_ATTACHED: u32 = 4;
pub const KABI_INPUT_TOUCHPAD: u32 = 8;
pub const KABI_INPUT_TOUCHSCREEN: u32 = 16;
pub const KABI_INPUT_PEN: u32 = 32;
pub const KABI_INPUT_SAME: i32 = -2147483648;
pub const KABI_INPUT_HAS_WHEEL: u32 = 1;
pub const KABI_INPUT_HAS_HWHEEL: u32 = 2;
pub const KABI_INPUT_WHEEL_HIRES: u32 = 4;
pub const KABI_INPUT_HAS_PRESSURE: u32 = 8;
pub const KABI_INPUT_HAS_TILT: u32 = 16;
pub const KABI_INPUT_HAS_TWIST: u32 = 32;
pub const KABI_INPUT_HAS_HOVER: u32 = 64;
pub const KABI_INPUT_HAS_ERASER: u32 = 128;
pub const KABI_INPUT_ABSOLUTE: u32 = 256;
pub const KABI_INPUT_HAS_LIGHTS: u32 = 512;
pub const KABI_INPUT_RING_MAGIC: u32 = 827476302;
pub const KABI_INPUT_RING_VERSION: u32 = 1;
pub const KABI_INPUT_RING_SLOTS: u32 = 4096;
pub const KABI_INPUT_RING_EVENTS_OFFSET: u32 = 4096;
pub const KABI_INPUT_KEY_PRESSED: u32 = 1;
pub const KABI_INPUT_KEY_REPEAT: u32 = 2;
pub const KABI_INITIAL_ROOT_HANDLE: u32 = 0;
pub const KABI_SERVICE_BIND: &[u8; 22] = b"Nocturne.Service.Bind\0";
pub const KABI_PAGE_SIZE: u64 = 4096;
pub const KABI_OK: u32 = 0;
pub const KABI_ERR_NOT_FOUND: u32 = 1;
pub const KABI_ERR_EXISTS: u32 = 2;
pub const KABI_ERR_DENIED: u32 = 3;
pub const KABI_ERR_NO_MEMORY: u32 = 4;
pub const KABI_ERR_INVALID: u32 = 5;
pub const KABI_ERR_WRONG_KIND: u32 = 6;
pub const KABI_ERR_NO_HANDLE: u32 = 7;
pub const KABI_ERR_BUSY: u32 = 8;
pub const KABI_ERR_NOT_READY: u32 = 9;
pub const KABI_ERR_CLOSED: u32 = 10;
pub const KABI_ERR_TIMEOUT: u32 = 11;
pub const KABI_ERR_CANCELLED: u32 = 12;
pub const KABI_ERR_TOO_LARGE: u32 = 13;
pub const KABI_ERR_NOT_EMPTY: u32 = 14;
pub const KABI_ERR_IO: u32 = 15;
pub const KABI_ERR_UNSUPPORTED: u32 = 16;
pub const KABI_ERR_BAD_ADDRESS: u32 = 17;
pub const KABI_ERR_STOPPED: u32 = 18;
pub const KABI_ERR_NOT_FOLDER: u32 = 19;
pub const KABI_ERR_IS_FOLDER: u32 = 20;
pub const KABI_ERR_READ_ONLY: u32 = 21;
pub const KABI_ERR_NO_SPACE: u32 = 22;
pub const KABI_ERR_NOT_PROGRAM: u32 = 23;
pub const KABI_ERR_NAME_TOO_LONG: u32 = 24;
pub const KABI_ERR_NO_APP: u32 = 25;
pub const KABI_ERR_TOO_MANY_ARGUMENTS: u32 = 26;
pub const KABI_ERR_CONNECTION_RESET: u32 = 27;
pub const KABI_ERR_CONNECTION_REFUSED: u32 = 28;
pub const KABI_ERR_ADDRESS_IN_USE: u32 = 29;
pub const KABI_ERR_NETWORK_DOWN: u32 = 30;
pub const KABI_ERR_NOT_CONNECTED: u32 = 31;
pub const KABI_ERR_UNREACHABLE: u32 = 32;
pub const KABI_ERR_PROTOCOL: u32 = 33;
pub const KABI_ERR_WRONG_GENERATION: u32 = 34;
pub const KABI_ERR_SUSPENDED: u32 = 35;
pub const KABI_ERR_INIT_CYCLE: u32 = 36;
pub const KABI_ERR_CORRUPT: u32 = 37;
pub const KABI_ERR_RESTART: u32 = 38;
pub const KABI_RESULT_CODES: u32 = 39;
pub const KABI_IMAGE_ENTRY: u32 = 1;
pub const KABI_IMAGE_PROGRAM: u32 = 2;
pub const KABI_IMAGE_NEW: u32 = 4;
pub const KABI_IMAGE_DEPENDENCY: u32 = 0;
pub const KABI_IMAGE_IMPLEMENTATION: u32 = 1;
pub const KABI_BINDING_UNDER_PROCESS: u32 = 0;
pub const KABI_BINDING_UNDER_DEFAULT: u32 = 1;
pub const KABI_KIND_DOCUMENT: u32 = 1;
pub const KABI_KIND_FOLDER: u32 = 2;
pub const KABI_KIND_CHANNEL: u32 = 3;
pub const KABI_KIND_SHARED: u32 = 5;
pub const KABI_KIND_APP: u32 = 6;
pub const KABI_KIND_EVENTS: u32 = 7;
pub const KABI_KIND_DEVICE: u32 = 8;
pub const KABI_KIND_TCP: u32 = 9;
pub const KABI_KIND_HAL_CLAIM: u32 = 10;
pub const KABI_KIND_PAGER: u32 = 11;
pub const KABI_KIND_WATCH: u32 = 13;
pub const KABI_KIND_CONSOLE: u32 = 15;
pub const KABI_KIND_CAPABILITY: u32 = 14;
pub const KABI_KIND_UDP: u32 = 16;
pub const KABI_KIND_ECHO: u32 = 17;
pub const KABI_KIND_DISPLAY_DRIVER: u32 = 18;
pub const KABI_KIND_HID_DEVICE: u32 = 19;
pub const KABI_KIND_AUDIO_PORT: u32 = 20;
pub const KABI_KIND_NET_DRIVER: u32 = 21;
pub const KABI_KIND_L2: u32 = 22;
pub const KABI_KIND_HAL_PEER: u32 = 23;
pub const KABI_KIND_GPU_ADAPTER: u32 = 24;
pub const KABI_KIND_GPU_FENCE: u32 = 25;
pub const KABI_KIND_GPU_POINT: u32 = 26;
pub const KABI_KIND_GPU_BUFFER: u32 = 27;
pub const KABI_KIND_CODE: u32 = 29;
pub const KABI_KIND_DISPLAY_COMPOSITOR: u32 = 30;
pub const KABI_KIND_DISPLAY_HEAD: u32 = 31;
pub const KABI_KIND_INPUT_RING: u32 = 32;
pub const KABI_KIND_BINDING: u32 = 33;
pub const KABI_WATCH_NAME: u32 = 1;
pub const KABI_WATCH_FOLDER: u32 = 2;
pub const KABI_WATCH_CHANGES_MAX: u32 = 4294967295;
pub const KABI_FOLDER_SYSTEM: &[u8; 19] = b"C:\\Nocturne\\System\0";
pub const KABI_FOLDER_PROGRAMS: &[u8; 12] = b"C:\\Programs\0";
pub const KABI_FOLDER_LIBRARIES: &[u8; 22] = b"C:\\Nocturne\\Libraries\0";
pub const KABI_FOLDER_DRIVERS: &[u8; 20] = b"C:\\Nocturne\\Drivers\0";
pub const KABI_FOLDER_FIRMWARE: &[u8; 21] = b"C:\\Nocturne\\Firmware\0";
pub const KABI_FOLDER_CERTIFICATES: &[u8; 25] = b"C:\\Nocturne\\Certificates\0";
pub const KABI_DOCUMENT_READ: u32 = 1;
pub const KABI_DOCUMENT_EDIT: u32 = 2;
pub const KABI_DOCUMENT_CREATE: u32 = 3;
pub const KABI_DOCUMENT_REPLACE: u32 = 4;
pub const KABI_COMMIT_WAIT: u32 = 1;
pub const KABI_COMMIT_START: u32 = 2;
pub const KABI_COMMIT_RESULT: u32 = 3;
pub const KABI_CLAIM_SHARED: u32 = 1;
pub const KABI_CLAIM_EXCLUSIVE: u32 = 2;
pub const KABI_CLAIM_WHOLE: u64 = 18446744073709551615;
pub const KABI_ENTRY_FIRST_BYTES: u32 = 280;
pub const KABI_STORE_SPACE_FIRST_BYTES: u32 = 32;
pub const KABI_CHANNEL_WAIT: u32 = 1;
pub const KABI_CHANNEL_PEEK: u32 = 2;
pub const KABI_CHANNEL_DISCARD: u32 = 4;
pub const KABI_LAUNCH_SAME_PROGRAM: u32 = 1;
pub const KABI_LAUNCH_TABLE: u32 = 2;
pub const KABI_STREAM_INPUT: u32 = 1;
pub const KABI_STREAM_OUTPUT: u32 = 2;
pub const KABI_STREAM_LOG: u32 = 4;
pub const KABI_STREAMS_ALL: u32 = 7;
pub const KABI_LAUNCH_MAX_BYTES: u64 = 4194304;
pub const KABI_APP_STOP_TREE: u32 = 1;
pub const KABI_FAULT_KINDS: u32 = 6;
pub const KABI_LAUNCH_STAGES: u32 = 5;
pub const KABI_EVENT_RECEIVABLE: u32 = 1;
pub const KABI_EVENT_SENDABLE: u32 = 2;
pub const KABI_EVENT_CLOSED: u32 = 4;
pub const KABI_EVENT_APP_ENDED: u32 = 8;
pub const KABI_EVENT_TIMER: u32 = 16;
pub const KABI_EVENT_ADDRESS: u32 = 32;
pub const KABI_EVENT_SAVED: u32 = 64;
pub const KABI_EVENT_POWER: u32 = 128;
pub const KABI_EVENT_ACPI_NOTIFY: u32 = 256;
pub const KABI_EVENT_WATCHABLE: u32 = 463;
pub const KABI_MEMORY_READ: u32 = 1;
pub const KABI_MEMORY_READ_WRITE: u32 = 2;
pub const KABI_MEMORY_NONE: u32 = 4;
pub const KABI_RESERVE_WRITE_RECORD: u32 = 1;
pub const KABI_WRITTEN_RESET: u32 = 1;
pub const KABI_CODE_TEXT: u32 = 1;
pub const KABI_CODE_CONSTANT: u32 = 2;
pub const KABI_CODE_DATA: u32 = 3;
pub const KABI_NS_PER_US: u64 = 1000;
pub const KABI_NS_PER_MS: u64 = 1000000;
pub const KABI_NS_PER_S: u64 = 1000000000;
pub const KABI_CLOCK_NEVER: u64 = 18446744073709551615;
pub const KABI_RTC_ZONE_MIN: i32 = -1440;
pub const KABI_RTC_ZONE_MAX: u32 = 1440;
pub const KABI_RTC_ZONE_UNSPECIFIED: u32 = 2047;
pub const KABI_SCHEDULE_FAIR: u32 = 0;
pub const KABI_SCHEDULE_DEADLINE: u32 = 1;
pub const KABI_SCHEDULE_WEIGHT_DEFAULT: u32 = 1024;
pub const KABI_SCHEDULE_PERIOD_MIN_NS: u64 = 125000;
pub const KABI_SCHEDULE_PERIOD_MAX_NS: u64 = 1000000000;
pub const KABI_SCHEDULE_SHARE_ONE: u32 = 65536;
pub const KABI_SCHEDULE_SHARE_MOST: u32 = 61440;
pub const KABI_THREAD_RUNNABLE: u32 = 0;
pub const KABI_THREAD_WAITING: u32 = 1;
pub const KABI_THREAD_ENDED: u32 = 2;
pub const KABI_CPU_AP_WORKERS: u32 = 1;
pub const KABI_CPU_SSE2: u32 = 2;
pub const KABI_CPU_AVX: u32 = 4;
pub const KABI_CPU_USER_THREADS: u32 = 8;
pub const KABI_HAL_CALL_IN_MAX: u32 = 65536;
pub const KABI_HAL_CALL_OUT_MAX: u32 = 1048576;
pub const KABI_HAL_POWER_SUSPEND: u32 = 1;
pub const KABI_HAL_POWER_RESUME: u32 = 2;
pub const KABI_HAL_FAULT_GONE: u32 = 3;
pub const KABI_HAL_FAULT_RECOVERABLE: u32 = 4;
pub const KABI_HAL_FAULT_FATAL: u32 = 5;
pub const KABI_HAL_POWER_TO_SLEEP: u32 = 16;
pub const KABI_HAL_POWER_TO_IMAGE: u32 = 32;
pub const KABI_HAL_POWER_TO_OFF: u32 = 48;
pub const KABI_DEVICE_CALL_IN_MAX: u32 = 65536;
pub const KABI_DEVICE_CALL_OUT_MAX: u32 = 1048576;
pub const KABI_DMA_CONTIGUOUS: u32 = 1;
pub const KABI_CACHE_DEFAULT: u32 = 0;
pub const KABI_CACHE_WRITE_BACK: u32 = 1;
pub const KABI_CACHE_WRITE_COMBINE: u32 = 2;
pub const KABI_CACHE_UNCACHED: u32 = 3;
pub const KABI_ACPI_NONE: u32 = 0;
pub const KABI_ACPI_INTEGER: u32 = 1;
pub const KABI_ACPI_STRING: u32 = 2;
pub const KABI_ACPI_BUFFER: u32 = 3;
pub const KABI_ACPI_PACKAGE: u32 = 4;
pub const KABI_ACPI_REFERENCE: u32 = 5;
pub const KABI_ACPI_SELF: u32 = 4294967295;
pub const KABI_ACPI_PARENT: u32 = 4294967294;
pub const KABI_ACPI_ARGS_MAX: u32 = 7;
pub const KABI_ACPI_DATA_MAX: u32 = 65536;
pub const KABI_ACPI_OUT_MAX: u32 = 1048576;
pub const KABI_POWER_OFF: u32 = 0;
pub const KABI_POWER_REBOOT: u32 = 1;
pub const KABI_POWER_SLEEP: u32 = 2;
pub const KABI_POWER_HIBERNATE: u32 = 3;
pub const KABI_DISPLAY_MODE_PREFERRED: u32 = 1;
pub const KABI_DISPLAY_MODE_NATIVE: u32 = 2;
pub const KABI_DISPLAY_MODE_VRR: u32 = 4;
pub const KABI_DISPLAY_MODE_YCBCR420: u32 = 8;
pub const KABI_DISPLAY_MODE_DSC: u32 = 16;
pub const KABI_DISPLAY_MODE_VRR_NATIVE: u32 = 32;
pub const KABI_DISPLAY_MODE_VRR_AVT: u32 = 64;
pub const KABI_DISPLAY_MODE_VRR_NO_SEAMLESS: u32 = 128;
pub const KABI_DISPLAY_MODE_VRR_INC_LIMITED: u32 = 256;
pub const KABI_DISPLAY_MODE_VRR_DEC_LIMITED: u32 = 512;
pub const KABI_DISPLAY_MODE_VRR_INC_JITTER: u32 = 1024;
pub const KABI_DISPLAY_MODE_VRR_DEC_JITTER: u32 = 2048;
pub const KABI_DISPLAY_MODE_DUAL_MODE: u32 = 4096;
pub const KABI_DISPLAY_STATE_CONNECTED: u32 = 1;
pub const KABI_DISPLAY_STATE_ON: u32 = 2;
pub const KABI_DISPLAY_STATE_PRIMARY: u32 = 4;
pub const KABI_DISPLAY_STATE_BACKLIGHT: u32 = 8;
pub const KABI_DISPLAY_STATE_DEEP: u32 = 32;
pub const KABI_DISPLAY_STATE_DSC: u32 = 64;
pub const KABI_DISPLAY_STATE_DITHER: u32 = 128;
pub const KABI_DISPLAY_STATE_TILED: u32 = 256;
pub const KABI_DISPLAY_STATE_ARVR_HMD: u32 = 512;
pub const KABI_DISPLAY_STATE_NATIVE_COLOR_DEFAULT: u32 = 1024;
pub const KABI_DISPLAY_BRIGHTNESS_MAX: u32 = 1000;
pub const KABI_DISPLAY_CONFIG_DITHER: u32 = 1;
pub const KABI_DISPLAY_CONFIG_PRIMARIES: u32 = 2;
pub const KABI_ARRANGE_PLACED: u32 = 1;
pub const KABI_ARRANGE_PRIMARY: u32 = 2;
pub const KABI_DISPLAY_SCALE_MIN: u32 = 100;
pub const KABI_DISPLAY_SCALE_MAX: u32 = 1000;
pub const KABI_WIN_RESIZABLE: u32 = 1;
pub const KABI_WIN_NO_DECOR: u32 = 2;
pub const KABI_WIN_CENTER: u32 = 4;
pub const KABI_WIN_START_MAXIMIZED: u32 = 8;
pub const KABI_WIN_ALWAYS_ON_TOP: u32 = 16;
pub const KABI_WIN_FRAME_QUEUE: u32 = 32;
pub const KABI_WIN_NO_CLOSE: u32 = 64;
pub const KABI_WIN_FRAME_EVENTS: u32 = 128;
pub const KABI_WIN_MAILBOX: u32 = 256;
pub const KABI_WIN_APP_SURFACES: u32 = 512;
pub const KABI_WIN_SUBMIT_LATEST: u32 = 1;
pub const KABI_WIN_SURFACES_MAX: u32 = 8;
pub const KABI_WIN_SIZE_MAX: u32 = 16384;
pub const KABI_WIN_STATE_VISIBLE: u32 = 1;
pub const KABI_WIN_STATE_FOCUSED: u32 = 2;
pub const KABI_WIN_STATE_FULLSCREEN: u32 = 4;
pub const KABI_WIN_STATE_DIRECT: u32 = 8;
pub const KABI_WIN_COLOR_SET_SPACE: u32 = 1;
pub const KABI_WIN_COLOR_SET_HDR: u32 = 2;
pub const KABI_POINTER_IMAGE_MAX: u32 = 256;
pub const KABI_PLACE_NO_FOCUS: u32 = 1;
pub const KABI_PLACE_BLEND: u32 = 2;
pub const KABI_SHELL_WINDOW_MINIMIZED: u32 = 1;
pub const KABI_SHELL_WINDOW_FOCUSED: u32 = 2;
pub const KABI_SHELL_WINDOW_FULLSCREEN: u32 = 4;
pub const KABI_SHELL_SERVICE: &[u8; 6] = b"shell\0";
pub const KABI_DISPLAY_TIMING_H_POSITIVE: u32 = 1;
pub const KABI_DISPLAY_TIMING_V_POSITIVE: u32 = 2;
pub const KABI_DISPLAY_PLANE_PRIMARY: u32 = 0;
pub const KABI_DISPLAY_PLANE_OVERLAY: u32 = 1;
pub const KABI_DISPLAY_PLANE_CURSOR: u32 = 2;
pub const KABI_DISPLAY_PLANE_SCALE: u32 = 1;
pub const KABI_DISPLAY_PLANE_FRONT: u32 = 2;
pub const KABI_DISPLAY_HEAD_VBLANK: u32 = 1;
pub const KABI_DISPLAY_HEAD_VRR: u32 = 2;
pub const KABI_DISPLAY_HEAD_HDR: u32 = 4;
pub const KABI_DISPLAY_HEAD_TIMESTAMP: u32 = 8;
pub const KABI_DISPLAY_CONNECTOR_BACKLIGHT: u32 = 1;
pub const KABI_DISPLAY_LINK_VRR: u32 = 1;
pub const KABI_DISPLAY_LINK_FIXED: u32 = 2;
pub const KABI_DISPLAY_LINK_YCBCR420: u32 = 4;
pub const KABI_DISPLAY_LINK_YCBCR444: u32 = 8;
pub const KABI_DISPLAY_LINK_YCBCR422: u32 = 16;
pub const KABI_DISPLAY_LINK_DSC: u32 = 32;
pub const KABI_DISPLAY_DSC_FMT_RGB: u32 = 1;
pub const KABI_DISPLAY_DSC_FMT_YCBCR444: u32 = 2;
pub const KABI_DISPLAY_DSC_FMT_SIMPLE_422: u32 = 4;
pub const KABI_DISPLAY_DSC_FMT_NATIVE_422: u32 = 8;
pub const KABI_DISPLAY_DSC_FMT_NATIVE_420: u32 = 16;
pub const KABI_DISPLAY_COMMIT_TEST: u32 = 1;
pub const KABI_DISPLAY_COMMIT_MODESET: u32 = 2;
pub const KABI_DISPLAY_COMMIT_VARIABLE: u32 = 4;
pub const KABI_DISPLAY_COMMIT_DSC: u32 = 8;
pub const KABI_DISPLAY_COMMIT_DITHER: u32 = 16;
pub const KABI_DISPLAY_BUFFER_CONTIGUOUS: u32 = 1;
pub const KABI_DISPLAY_BACKLIGHT_READ: u32 = 4294967295;
pub const KABI_DISPLAY_HEAD_STATE_ON: u32 = 1;
pub const KABI_DISPLAY_HEAD_STATE_SUSPENDED: u32 = 2;
pub const KABI_DISPLAY_HEAD_STATE_FRONT: u32 = 4;
pub const KABI_DISPLAY_HEAD_COMMIT_VARIABLE: u32 = 1;
pub const KABI_DISPLAY_HEAD_COMMIT_TEST: u32 = 2;
pub const KABI_DISPLAY_HEAD_DAMAGE_MAX: u32 = 8;
pub const KABI_GPU_DISPLAY: u32 = 1;
pub const KABI_GPU_CPU_DRIVER: &[u8; 16] = b"vulkan-cpu.NLIB\0";
pub const KABI_GPU_SURFACE_WINDOW: u32 = 16;
pub const KABI_GPU_LAYOUT_LINEAR: u64 = 0;
pub const KABI_GPU_BUFFER_FIRST_BYTES: u32 = 48;
pub const KABI_NET_ADAPTER_PRESENT: u32 = 1;
pub const KABI_NET_ADAPTER_LINK: u32 = 2;
pub const KABI_NET_ADAPTER_LOOPBACK: u32 = 4;
pub const KABI_NET_ADAPTER_IPV6: u32 = 8;
pub const KABI_NET_ADAPTER_RA_MANAGED: u32 = 16;
pub const KABI_NET_ADAPTER_RA_OTHER: u32 = 32;
pub const KABI_NET_CONFIG_IPV6: u32 = 1;
pub const KABI_NET_CONFIG_SLAAC: u32 = 2;
pub const KABI_NET_CONFIG_TEMPORARY: u32 = 4;
pub const KABI_NET_CONFIG_DEFAULT: u32 = 7;
pub const KABI_NET_UDP_GROUP: u32 = 1;
pub const KABI_NET_RING_ALIGN: u32 = 8;
pub const KABI_TCP_KEEPALIVE_START_IDLE: u64 = 7200000000000;
pub const KABI_TCP_KEEPALIVE_START_INTERVAL: u64 = 0;
pub const KABI_TCP_KEEPALIVE_START_PROBES: u32 = 0;
pub const KABI_TCP_GIVE_UP_START: u64 = 100000000000;
pub const KABI_NET_SOURCE_PUBLIC: u32 = 1;
pub const KABI_NET_TCP_MORE: u32 = 1;
pub const KABI_NET_OFFLOAD_TX_IPV4_CSUM: u32 = 1;
pub const KABI_NET_OFFLOAD_TX_TCP4_CSUM: u32 = 2;
pub const KABI_NET_OFFLOAD_TX_UDP4_CSUM: u32 = 4;
pub const KABI_NET_OFFLOAD_TX_TCP6_CSUM: u32 = 8;
pub const KABI_NET_OFFLOAD_TX_UDP6_CSUM: u32 = 16;
pub const KABI_NET_OFFLOAD_TX_IPV6_EXT: u32 = 32;
pub const KABI_NET_OFFLOAD_TX_TSO4: u32 = 64;
pub const KABI_NET_OFFLOAD_TX_TSO6: u32 = 128;
pub const KABI_NET_OFFLOAD_TX_USO4: u32 = 256;
pub const KABI_NET_OFFLOAD_TX_USO6: u32 = 512;
pub const KABI_NET_OFFLOAD_TX_VLAN: u32 = 1024;
pub const KABI_NET_OFFLOAD_RX_CSUM: u32 = 65536;
pub const KABI_NET_OFFLOAD_RX_COALESCE: u32 = 262144;
pub const KABI_NET_FRAME_IPV4_OK: u32 = 2;
pub const KABI_NET_FRAME_L4_OK: u32 = 4;
pub const KABI_NET_FRAME_COALESCED: u32 = 16;
pub const KABI_NET_FRAME_ERROR: u32 = 32;
pub const KABI_NET_FILTER_PROMISCUOUS: u32 = 1;
pub const KABI_NET_FILTER_ALL_MULTICAST: u32 = 2;
pub const KABI_NET_FILTER_BROADCAST: u32 = 4;
pub const KABI_DNS_NAME_WIRE_BYTES: u32 = 255;
pub const KABI_DNS_NAME_TEXT_BYTES: u32 = 254;
pub const KABI_AUDIO_PORT_DEVICE_WALKS: u32 = 1;
pub const KABI_AUDIO_PORT_SLOW_RESTART: u32 = 2;
pub const KABI_AUDIO_SERVICE: &[u8; 6] = b"audio\0";
pub const KABI_AUDIO_CAPTURE_WAIT: u32 = 1;
pub const KABI_AUDIO_CLOCK_DEVICE: u32 = 1;
pub const KABI_AUDIO_CLOCK_ESTIMATED: u32 = 2;
pub const KABI_AUDIO_CLOCK_REMOTE: u32 = 4;
pub const KABI_AUDIO_WAIT: u32 = 1;
pub const KABI_INPUT_SPEED_LOWEST: i32 = -2;
pub const KABI_INPUT_SPEED_HIGHEST: u32 = 2;
pub const KABI_INPUT_REPEAT_DELAY_LOWEST_MS: u32 = 250;
pub const KABI_INPUT_REPEAT_DELAY_HIGHEST_MS: u32 = 1000;
pub const KABI_INPUT_REPEAT_DELAY_STEP_MS: u32 = 250;
pub const KABI_INPUT_REPEAT_INTERVAL_LOWEST_MS: u32 = 4;
pub const KABI_INPUT_REPEAT_INTERVAL_HIGHEST_MS: u32 = 1020;
pub const KABI_INPUT_REPEAT_INTERVAL_STEP_MS: u32 = 4;
pub const KABI_INPUT_DOUBLE_CLICK_LOWEST_MS: u32 = 200;
pub const KABI_INPUT_DOUBLE_CLICK_HIGHEST_MS: u32 = 900;
pub const KABI_INPUT_DOUBLE_CLICK_STEP_MS: u32 = 50;
pub const KABI_COOLING_LIMIT_LOWEST: u32 = 1;
pub const KABI_COOLING_LIMIT_HIGHEST: u32 = 5;
pub const KABI_SETTING_ENUM: u32 = 16;
pub const KABI_SETTING_STRING: u32 = 17;
pub const KABI_SETTING_NET_FIXED: u32 = 18;
pub const KABI_SETTING_AUTO_INT: u32 = 19;
pub const KABI_SETTING_LIST: u32 = 1;
pub const KABI_SETTING_AT_START: u32 = 2;
pub const KABI_SETTING_RECORDS: u32 = 4;
pub const KABI_SETTING_UNAVAILABLE: u32 = 8;
pub const KABI_SETTING_CHOICES_MAX: u32 = 16;
pub const KABI_SETTING_NAME_MAX: u32 = 48;
pub const KABI_BOOT_RECORD_MAGIC: u32 = 1413634638;
pub const KABI_BOOT_RECORD_FORMAT: u32 = 2;
pub const KABI_BOOT_RECORD_SLOT: u32 = 4096;
pub const KABI_BOOT_RECORD_BYTES: u32 = 8192;
pub const KABI_TIME_ZONE_NAME_MAX: u32 = 40;
pub const KABI_HOST_LABEL_MAX: u32 = 63;
pub const KABI_DOMAIN_PROGRAM: u32 = 4294967295;
pub const KABI_SETTING_LABEL_MAX: u32 = 64;
pub const KABI_SETTING_ABOUT_MAX: u32 = 160;
pub const KABI_SETTING_OPTIONS_MAX: u32 = 256;
pub const KABI_SETTING_TEXT_MAX: u32 = 128;
pub const KABI_SETTING_VALUE_MAX: u32 = 65536;
pub const KABI_SETTING_DECL_SECRET: u32 = 1;
pub const KABI_SETTING_DECL_UNAVAILABLE: u32 = 4;
pub const KABI_SETTING_DECL_READ_ONLY: u32 = 8;
pub const KABI_SETTING_ANY: u32 = 4294967295;
pub const KABI_SETTINGS_SERVICE: &[u8; 9] = b"settings\0";
pub const KABI_SETTINGS_MESSAGE_MAX: u64 = 131128;
pub const KABI_HAL_PROP_BUS: u32 = 1751215105;
pub const KABI_HAL_PREFETCHABLE: u32 = 1;
pub const KABI_HAL_GSI_LEVEL: u32 = 2;
pub const KABI_HAL_GSI_ACTIVE_LOW: u32 = 4;
pub const KABI_HAL_GSI_SHARED: u32 = 8;
pub const KABI_HAL_GSI_WAKE: u32 = 16;
pub const KABI_HAL_LINK_SHARED: u32 = 1;
pub const KABI_HAL_LINK_DEVICE_STARTS: u32 = 2;
pub const KABI_HAL_GPIO_INTERRUPT: u32 = 4;
pub const KABI_HAL_GPIO_EDGE: u32 = 8;
pub const KABI_HAL_GPIO_WAKE: u32 = 16;
pub const KABI_HAL_REACH_PHYSICAL: u32 = 1;
pub const KABI_HAL_REACH_UNCONFIRMED: u32 = 2;
pub const KABI_HAL_REACH_INTERRUPTS: u32 = 4;
pub const KABI_HAL_DRIVER_MAX: u32 = 48;
pub const KABI_HAL_CPU_ANY: u32 = 4294967295;
pub const KABI_HAL_PEER_READ: u32 = 1;
pub const KABI_HAL_PEER_WRITE: u32 = 2;
pub const KABI_BUS_ROOT: u32 = 1919905536;
pub const KABI_BUS_PCI: u32 = 1885563136;
pub const KABI_PROP_PCI_VENDOR: u32 = 1885563137;
pub const KABI_PROP_PCI_DEVICE: u32 = 1885563138;
pub const KABI_PROP_PCI_CLASS: u32 = 1885563139;
pub const KABI_PROP_PCI_REVISION: u32 = 1885563140;
pub const KABI_PROP_PCI_SUBSYSTEM_VENDOR: u32 = 1885563141;
pub const KABI_PROP_PCI_SUBSYSTEM: u32 = 1885563142;
pub const KABI_PROP_PCI_ADDRESS: u32 = 1885563143;
pub const KABI_PROP_PCI_VIRTUAL: u32 = 1885563144;
pub const KABI_PCI_CALL_INFO: u32 = 1;
pub const KABI_PCI_CALL_CONFIG_READ: u32 = 2;
pub const KABI_PCI_CALL_CONFIG_WRITE: u32 = 3;
pub const KABI_PCI_HAS_UPSTREAM: u32 = 1;
pub const KABI_PCI_BAR_MEMORY: u32 = 1;
pub const KABI_PCI_BAR_64BIT: u32 = 2;
pub const KABI_PCI_BAR_PREFETCH: u32 = 4;
pub const KABI_PCI_BAR_IO: u32 = 8;
pub const KABI_PCI_SELF: u64 = 4294967296;
pub const KABI_PROP_SCREEN_OWNER: u32 = 1935897089;
pub const KABI_PROP_SCREEN_WIDTH: u32 = 1935897090;
pub const KABI_PROP_SCREEN_HEIGHT: u32 = 1935897091;
pub const KABI_PROP_SCREEN_PITCH: u32 = 1935897092;
pub const KABI_PROP_SCREEN_FORMAT: u32 = 1935897093;
pub const KABI_PROP_SCREEN_ADDRESS: u32 = 1935897094;
pub const KABI_PROP_SCREEN_SIZE: u32 = 1935897095;
pub const KABI_BUS_USB: u32 = 1970496000;
pub const KABI_BUS_USB_INTERFACE: u32 = 1970497792;
pub const KABI_PROP_USB_VENDOR: u32 = 1970496001;
pub const KABI_PROP_USB_PRODUCT: u32 = 1970496002;
pub const KABI_PROP_USB_RELEASE: u32 = 1970496003;
pub const KABI_PROP_USB_CLASS: u32 = 1970496004;
pub const KABI_PROP_USB_INTERFACE: u32 = 1970496005;
pub const KABI_PROP_USB_SPEED: u32 = 1970496006;
pub const KABI_USB_DIR_IN: u32 = 128;
pub const KABI_USB_CALL_INFO: u32 = 1;
pub const KABI_USB_CALL_CONTROL: u32 = 2;
pub const KABI_USB_CALL_TRANSFER: u32 = 3;
pub const KABI_USB_CALL_CLEAR_HALT: u32 = 4;
pub const KABI_USB_CALL_ALTERNATE: u32 = 5;
pub const KABI_USB_CALL_ISOCHRONOUS: u32 = 6;
pub const KABI_BUS_HID: u32 = 1751737344;
pub const KABI_PROP_HID_VENDOR: u32 = 1751737345;
pub const KABI_PROP_HID_PRODUCT: u32 = 1751737346;
pub const KABI_PROP_HID_VERSION: u32 = 1751737347;
pub const KABI_PROP_HID_USAGE: u32 = 1751737348;
pub const KABI_PROP_HID_DESCRIPTOR: u32 = 1751737349;
pub const KABI_PROP_HID_TRANSPORT: u32 = 1751737350;
pub const KABI_PROP_HID_RATE: u32 = 1751737351;
pub const KABI_BUS_HDA: u32 = 1751408896;
pub const KABI_PROP_HDA_VENDOR: u32 = 1751408897;
pub const KABI_PROP_HDA_DEVICE: u32 = 1751408898;
pub const KABI_PROP_HDA_SUBSYSTEM: u32 = 1751408899;
pub const KABI_PROP_HDA_REVISION: u32 = 1751408900;
pub const KABI_PROP_HDA_GROUP: u32 = 1751408901;
pub const KABI_PROP_HDA_ADDRESS: u32 = 1751408902;
pub const KABI_BUS_ACPI: u32 = 1633906688;
pub const KABI_PROP_ACPI_ID: u32 = 1633906689;
pub const KABI_PROP_ACPI_UID: u32 = 1633906690;
pub const KABI_PROP_ACPI_PATH: u32 = 1633906691;
pub const KABI_PROP_ACPI_TPM_START: u32 = 1633906692;
pub const KABI_PROP_ACPI_TPM_CONTROL: u32 = 1633906693;
pub const KABI_PROP_ACPI_TPM_PARAMS: u32 = 1633906694;
pub const KABI_PROP_ACPI_KIND: u32 = 1633906695;
pub const KABI_ACPI_KIND_DEVICE: u32 = 1;
pub const KABI_ACPI_KIND_THERMAL_ZONE: u32 = 2;
pub const KABI_BUS_WMI: u32 = 2003659008;
pub const KABI_PROP_WMI_GUID: u32 = 2003659009;
pub const KABI_PROP_WMI_OBJECT: u32 = 2003659010;
pub const KABI_PROP_WMI_NOTIFY: u32 = 2003659011;
pub const KABI_PROP_WMI_INSTANCES: u32 = 2003659012;
pub const KABI_PROP_WMI_FLAGS: u32 = 2003659013;
pub const KABI_WMI_EXPENSIVE: u32 = 1;
pub const KABI_WMI_METHOD: u32 = 2;
pub const KABI_WMI_STRING: u32 = 4;
pub const KABI_WMI_EVENT: u32 = 8;
pub const KABI_BUS_FIXED: u32 = 1718188032;
pub const KABI_PROP_FIXED_NAME: u32 = 1718188033;
pub const KABI_OFFER_DISK: u32 = 1868981249;
pub const KABI_OFFER_NET: u32 = 1868983809;
pub const KABI_OFFER_AUDIO: u32 = 1868980481;
pub const KABI_OFFER_INPUT: u32 = 1868982529;
pub const KABI_OFFER_SCREEN: u32 = 1868985089;
pub const KABI_OFFER_GPU: u32 = 1868982017;
pub const N_DMA_NODE_DEVICE: i32 = -1;
pub const N_TIME_ZONE_ABBREVIATION_MAX: u32 = 8;
pub const N_LINE_SECRET: u32 = 1;
pub const N_LINE_INTERRUPTED: i32 = -2;
pub const N_NET_IP_TEXT_BYTES: u32 = 64;
pub const SOUND_RATE: u32 = 48000;
pub const SOUND_QUEUE: u32 = 8192;
pub const KABI_SERVICE_NAME_MAX: u32 = 64;
pub const KABI_SERVICE_ARGUMENT_MAX: u32 = 16;
pub const KABI_SERVICE_PROGRAM_MAX: u32 = 64;
pub const KABI_SERVICE_MANAGER: &[u8; 9] = b"services\0";
pub const KABI_SERVICE_HANDLE_CONTROL: u32 = 0;
pub const KABI_SERVICE_READY: u32 = 1;
pub const KABI_SERVICE_SESSION_BEGIN: u32 = 2;
pub const KABI_SERVICE_SESSION_END: u32 = 3;
pub const KABI_DOCUMENT_WINDOW_PROGRAM: &[u8; 29] = b"C:\\Nocturne\\System\\files.NOS\0";
pub const KABI_DOCUMENT_WINDOW_HANDLE: u32 = 0;
pub const KABI_ACCOUNT_NAME_MAX: u32 = 64;
pub const KABI_ACCOUNT_PASSWORD_MAX: u32 = 256;
pub const KABI_ACCOUNT_FOLDER_MAX: u32 = 96;
pub const KABI_PROGRAM_MENU: u32 = 1;
pub const KABI_PROGRAM_DESKTOP: u32 = 2;
pub const KABI_PROGRAM_INPUT_METHOD: u32 = 4;
pub const KABI_PROGRAM_OS: u32 = 8;
pub const KABI_PROGRAM_USER: u32 = 16;
pub const KABI_PROGRAM_ANY_TYPE: &[u8; 2] = b"*\0";
pub const KABI_MACHINE_CHOSEN: u32 = 1;
pub const KABI_DNS_FAMILY_IPV4: u32 = 1;
pub const KABI_DNS_FAMILY_IPV6: u32 = 2;
pub const __STDC_VERSION_TIME_H__: i64 = 202311;
pub const TIME_UTC: u32 = 1;
pub const TIME_MONOTONIC: u32 = 2;
pub const TIME_ACTIVE: u32 = 3;
pub const CLOCKS_PER_SEC: i64 = 1000000000;
pub const __STDC_VERSION_STDLIB_H__: i64 = 202311;
pub const EXIT_SUCCESS: u32 = 0;
pub const EXIT_FAILURE: u32 = 1;
pub const RAND_MAX: u32 = 2147483647;
pub const MB_CUR_MAX: u64 = 4;
pub const __STDC_VERSION_STRING_H__: i64 = 202311;
pub const TSS_DTOR_ITERATIONS: u32 = 4;
pub const HTTP_CONTENT_ENCODING_MAX: u32 = 16;
pub const HTTP_URL_MAX: u32 = 16384;
pub const HTTP_ACCEPT_ENCODING: &[u8; 18] = b"gzip, deflate, br\0";
pub const HTTP_RESPONSE_BODY_MAX: u64 = 4294967295;
pub const EDOM: u32 = 101;
pub const ERANGE: u32 = 102;
pub const EILSEQ: u32 = 103;
pub const __STDC_VERSION_ASSERT_H__: i64 = 202311;
pub const __STDC_VERSION_FENV_H__: i64 = 202311;
pub const FE_INVALID: u32 = 1;
pub const FE_DIVBYZERO: u32 = 4;
pub const FE_OVERFLOW: u32 = 8;
pub const FE_UNDERFLOW: u32 = 16;
pub const FE_INEXACT: u32 = 32;
pub const FE_ALL_EXCEPT: u32 = 61;
pub const FE_TONEAREST: u32 = 0;
pub const FE_DOWNWARD: u32 = 1024;
pub const FE_UPWARD: u32 = 2048;
pub const FE_TOWARDZERO: u32 = 3072;
pub const __STDC_VERSION_INTTYPES_H__: i64 = 202311;
pub const PRId8: &[u8; 2] = b"d\0";
pub const PRId16: &[u8; 2] = b"d\0";
pub const PRId32: &[u8; 2] = b"d\0";
pub const PRId64: &[u8; 3] = b"ld\0";
pub const PRIdLEAST8: &[u8; 2] = b"d\0";
pub const PRIdLEAST16: &[u8; 2] = b"d\0";
pub const PRIdLEAST32: &[u8; 2] = b"d\0";
pub const PRIdLEAST64: &[u8; 3] = b"ld\0";
pub const PRIdFAST8: &[u8; 2] = b"d\0";
pub const PRIdFAST16: &[u8; 2] = b"d\0";
pub const PRIdFAST32: &[u8; 2] = b"d\0";
pub const PRIdFAST64: &[u8; 3] = b"ld\0";
pub const PRIdMAX: &[u8; 3] = b"ld\0";
pub const PRIdPTR: &[u8; 3] = b"ld\0";
pub const PRIi8: &[u8; 2] = b"i\0";
pub const PRIi16: &[u8; 2] = b"i\0";
pub const PRIi32: &[u8; 2] = b"i\0";
pub const PRIi64: &[u8; 3] = b"li\0";
pub const PRIiLEAST8: &[u8; 2] = b"i\0";
pub const PRIiLEAST16: &[u8; 2] = b"i\0";
pub const PRIiLEAST32: &[u8; 2] = b"i\0";
pub const PRIiLEAST64: &[u8; 3] = b"li\0";
pub const PRIiFAST8: &[u8; 2] = b"i\0";
pub const PRIiFAST16: &[u8; 2] = b"i\0";
pub const PRIiFAST32: &[u8; 2] = b"i\0";
pub const PRIiFAST64: &[u8; 3] = b"li\0";
pub const PRIiMAX: &[u8; 3] = b"li\0";
pub const PRIiPTR: &[u8; 3] = b"li\0";
pub const PRIo8: &[u8; 2] = b"o\0";
pub const PRIo16: &[u8; 2] = b"o\0";
pub const PRIo32: &[u8; 2] = b"o\0";
pub const PRIo64: &[u8; 3] = b"lo\0";
pub const PRIoLEAST8: &[u8; 2] = b"o\0";
pub const PRIoLEAST16: &[u8; 2] = b"o\0";
pub const PRIoLEAST32: &[u8; 2] = b"o\0";
pub const PRIoLEAST64: &[u8; 3] = b"lo\0";
pub const PRIoFAST8: &[u8; 2] = b"o\0";
pub const PRIoFAST16: &[u8; 2] = b"o\0";
pub const PRIoFAST32: &[u8; 2] = b"o\0";
pub const PRIoFAST64: &[u8; 3] = b"lo\0";
pub const PRIoMAX: &[u8; 3] = b"lo\0";
pub const PRIoPTR: &[u8; 3] = b"lo\0";
pub const PRIu8: &[u8; 2] = b"u\0";
pub const PRIu16: &[u8; 2] = b"u\0";
pub const PRIu32: &[u8; 2] = b"u\0";
pub const PRIu64: &[u8; 3] = b"lu\0";
pub const PRIuLEAST8: &[u8; 2] = b"u\0";
pub const PRIuLEAST16: &[u8; 2] = b"u\0";
pub const PRIuLEAST32: &[u8; 2] = b"u\0";
pub const PRIuLEAST64: &[u8; 3] = b"lu\0";
pub const PRIuFAST8: &[u8; 2] = b"u\0";
pub const PRIuFAST16: &[u8; 2] = b"u\0";
pub const PRIuFAST32: &[u8; 2] = b"u\0";
pub const PRIuFAST64: &[u8; 3] = b"lu\0";
pub const PRIuMAX: &[u8; 3] = b"lu\0";
pub const PRIuPTR: &[u8; 3] = b"lu\0";
pub const PRIx8: &[u8; 2] = b"x\0";
pub const PRIx16: &[u8; 2] = b"x\0";
pub const PRIx32: &[u8; 2] = b"x\0";
pub const PRIx64: &[u8; 3] = b"lx\0";
pub const PRIxLEAST8: &[u8; 2] = b"x\0";
pub const PRIxLEAST16: &[u8; 2] = b"x\0";
pub const PRIxLEAST32: &[u8; 2] = b"x\0";
pub const PRIxLEAST64: &[u8; 3] = b"lx\0";
pub const PRIxFAST8: &[u8; 2] = b"x\0";
pub const PRIxFAST16: &[u8; 2] = b"x\0";
pub const PRIxFAST32: &[u8; 2] = b"x\0";
pub const PRIxFAST64: &[u8; 3] = b"lx\0";
pub const PRIxMAX: &[u8; 3] = b"lx\0";
pub const PRIxPTR: &[u8; 3] = b"lx\0";
pub const PRIX8: &[u8; 2] = b"X\0";
pub const PRIX16: &[u8; 2] = b"X\0";
pub const PRIX32: &[u8; 2] = b"X\0";
pub const PRIX64: &[u8; 3] = b"lX\0";
pub const PRIXLEAST8: &[u8; 2] = b"X\0";
pub const PRIXLEAST16: &[u8; 2] = b"X\0";
pub const PRIXLEAST32: &[u8; 2] = b"X\0";
pub const PRIXLEAST64: &[u8; 3] = b"lX\0";
pub const PRIXFAST8: &[u8; 2] = b"X\0";
pub const PRIXFAST16: &[u8; 2] = b"X\0";
pub const PRIXFAST32: &[u8; 2] = b"X\0";
pub const PRIXFAST64: &[u8; 3] = b"lX\0";
pub const PRIXMAX: &[u8; 3] = b"lX\0";
pub const PRIXPTR: &[u8; 3] = b"lX\0";
pub const PRIb8: &[u8; 2] = b"b\0";
pub const PRIb16: &[u8; 2] = b"b\0";
pub const PRIb32: &[u8; 2] = b"b\0";
pub const PRIb64: &[u8; 3] = b"lb\0";
pub const PRIbLEAST8: &[u8; 2] = b"b\0";
pub const PRIbLEAST16: &[u8; 2] = b"b\0";
pub const PRIbLEAST32: &[u8; 2] = b"b\0";
pub const PRIbLEAST64: &[u8; 3] = b"lb\0";
pub const PRIbFAST8: &[u8; 2] = b"b\0";
pub const PRIbFAST16: &[u8; 2] = b"b\0";
pub const PRIbFAST32: &[u8; 2] = b"b\0";
pub const PRIbFAST64: &[u8; 3] = b"lb\0";
pub const PRIbMAX: &[u8; 3] = b"lb\0";
pub const PRIbPTR: &[u8; 3] = b"lb\0";
pub const PRIB8: &[u8; 2] = b"B\0";
pub const PRIB16: &[u8; 2] = b"B\0";
pub const PRIB32: &[u8; 2] = b"B\0";
pub const PRIB64: &[u8; 3] = b"lB\0";
pub const PRIBLEAST8: &[u8; 2] = b"B\0";
pub const PRIBLEAST16: &[u8; 2] = b"B\0";
pub const PRIBLEAST32: &[u8; 2] = b"B\0";
pub const PRIBLEAST64: &[u8; 3] = b"lB\0";
pub const PRIBFAST8: &[u8; 2] = b"B\0";
pub const PRIBFAST16: &[u8; 2] = b"B\0";
pub const PRIBFAST32: &[u8; 2] = b"B\0";
pub const PRIBFAST64: &[u8; 3] = b"lB\0";
pub const PRIBMAX: &[u8; 3] = b"lB\0";
pub const PRIBPTR: &[u8; 3] = b"lB\0";
pub const SCNd8: &[u8; 4] = b"hhd\0";
pub const SCNd16: &[u8; 3] = b"hd\0";
pub const SCNd32: &[u8; 2] = b"d\0";
pub const SCNd64: &[u8; 3] = b"ld\0";
pub const SCNdLEAST8: &[u8; 4] = b"hhd\0";
pub const SCNdLEAST16: &[u8; 3] = b"hd\0";
pub const SCNdLEAST32: &[u8; 2] = b"d\0";
pub const SCNdLEAST64: &[u8; 3] = b"ld\0";
pub const SCNdFAST8: &[u8; 4] = b"hhd\0";
pub const SCNdFAST16: &[u8; 3] = b"hd\0";
pub const SCNdFAST32: &[u8; 2] = b"d\0";
pub const SCNdFAST64: &[u8; 3] = b"ld\0";
pub const SCNdMAX: &[u8; 3] = b"ld\0";
pub const SCNdPTR: &[u8; 3] = b"ld\0";
pub const SCNi8: &[u8; 4] = b"hhi\0";
pub const SCNi16: &[u8; 3] = b"hi\0";
pub const SCNi32: &[u8; 2] = b"i\0";
pub const SCNi64: &[u8; 3] = b"li\0";
pub const SCNiLEAST8: &[u8; 4] = b"hhi\0";
pub const SCNiLEAST16: &[u8; 3] = b"hi\0";
pub const SCNiLEAST32: &[u8; 2] = b"i\0";
pub const SCNiLEAST64: &[u8; 3] = b"li\0";
pub const SCNiFAST8: &[u8; 4] = b"hhi\0";
pub const SCNiFAST16: &[u8; 3] = b"hi\0";
pub const SCNiFAST32: &[u8; 2] = b"i\0";
pub const SCNiFAST64: &[u8; 3] = b"li\0";
pub const SCNiMAX: &[u8; 3] = b"li\0";
pub const SCNiPTR: &[u8; 3] = b"li\0";
pub const SCNo8: &[u8; 4] = b"hho\0";
pub const SCNo16: &[u8; 3] = b"ho\0";
pub const SCNo32: &[u8; 2] = b"o\0";
pub const SCNo64: &[u8; 3] = b"lo\0";
pub const SCNoLEAST8: &[u8; 4] = b"hho\0";
pub const SCNoLEAST16: &[u8; 3] = b"ho\0";
pub const SCNoLEAST32: &[u8; 2] = b"o\0";
pub const SCNoLEAST64: &[u8; 3] = b"lo\0";
pub const SCNoFAST8: &[u8; 4] = b"hho\0";
pub const SCNoFAST16: &[u8; 3] = b"ho\0";
pub const SCNoFAST32: &[u8; 2] = b"o\0";
pub const SCNoFAST64: &[u8; 3] = b"lo\0";
pub const SCNoMAX: &[u8; 3] = b"lo\0";
pub const SCNoPTR: &[u8; 3] = b"lo\0";
pub const SCNu8: &[u8; 4] = b"hhu\0";
pub const SCNu16: &[u8; 3] = b"hu\0";
pub const SCNu32: &[u8; 2] = b"u\0";
pub const SCNu64: &[u8; 3] = b"lu\0";
pub const SCNuLEAST8: &[u8; 4] = b"hhu\0";
pub const SCNuLEAST16: &[u8; 3] = b"hu\0";
pub const SCNuLEAST32: &[u8; 2] = b"u\0";
pub const SCNuLEAST64: &[u8; 3] = b"lu\0";
pub const SCNuFAST8: &[u8; 4] = b"hhu\0";
pub const SCNuFAST16: &[u8; 3] = b"hu\0";
pub const SCNuFAST32: &[u8; 2] = b"u\0";
pub const SCNuFAST64: &[u8; 3] = b"lu\0";
pub const SCNuMAX: &[u8; 3] = b"lu\0";
pub const SCNuPTR: &[u8; 3] = b"lu\0";
pub const SCNx8: &[u8; 4] = b"hhx\0";
pub const SCNx16: &[u8; 3] = b"hx\0";
pub const SCNx32: &[u8; 2] = b"x\0";
pub const SCNx64: &[u8; 3] = b"lx\0";
pub const SCNxLEAST8: &[u8; 4] = b"hhx\0";
pub const SCNxLEAST16: &[u8; 3] = b"hx\0";
pub const SCNxLEAST32: &[u8; 2] = b"x\0";
pub const SCNxLEAST64: &[u8; 3] = b"lx\0";
pub const SCNxFAST8: &[u8; 4] = b"hhx\0";
pub const SCNxFAST16: &[u8; 3] = b"hx\0";
pub const SCNxFAST32: &[u8; 2] = b"x\0";
pub const SCNxFAST64: &[u8; 3] = b"lx\0";
pub const SCNxMAX: &[u8; 3] = b"lx\0";
pub const SCNxPTR: &[u8; 3] = b"lx\0";
pub const SCNb8: &[u8; 4] = b"hhb\0";
pub const SCNb16: &[u8; 3] = b"hb\0";
pub const SCNb32: &[u8; 2] = b"b\0";
pub const SCNb64: &[u8; 3] = b"lb\0";
pub const SCNbLEAST8: &[u8; 4] = b"hhb\0";
pub const SCNbLEAST16: &[u8; 3] = b"hb\0";
pub const SCNbLEAST32: &[u8; 2] = b"b\0";
pub const SCNbLEAST64: &[u8; 3] = b"lb\0";
pub const SCNbFAST8: &[u8; 4] = b"hhb\0";
pub const SCNbFAST16: &[u8; 3] = b"hb\0";
pub const SCNbFAST32: &[u8; 2] = b"b\0";
pub const SCNbFAST64: &[u8; 3] = b"lb\0";
pub const SCNbMAX: &[u8; 3] = b"lb\0";
pub const SCNbPTR: &[u8; 3] = b"lb\0";
pub const LC_ALL: u32 = 0;
pub const LC_COLLATE: u32 = 1;
pub const LC_CTYPE: u32 = 2;
pub const LC_MONETARY: u32 = 3;
pub const LC_NUMERIC: u32 = 4;
pub const LC_TIME: u32 = 5;
pub const FP_NAN: u32 = 0;
pub const FP_INFINITE: u32 = 1;
pub const FP_ZERO: u32 = 2;
pub const FP_SUBNORMAL: u32 = 3;
pub const FP_NORMAL: u32 = 4;
pub const FP_ILOGB0: i32 = -2147483648;
pub const FP_ILOGBNAN: i32 = -2147483648;
pub const MATH_ERRNO: u32 = 1;
pub const MATH_ERREXCEPT: u32 = 2;
pub const math_errhandling: u32 = 2;
pub const __STDC_VERSION_SETJMP_H__: i64 = 202311;
pub const SIGABRT: u32 = 1;
pub const SIGFPE: u32 = 2;
pub const SIGILL: u32 = 3;
pub const SIGINT: u32 = 4;
pub const SIGSEGV: u32 = 5;
pub const SIGTERM: u32 = 6;
pub const __STDC_VERSION_STDBIT_H__: i64 = 202311;
pub const __STDC_ENDIAN_LITTLE__: u32 = 1234;
pub const __STDC_ENDIAN_BIG__: u32 = 4321;
pub const __STDC_ENDIAN_NATIVE__: u32 = 1234;
pub const __STDC_VERSION_STDIO_H__: i64 = 202311;
pub const EOF: i32 = -1;
pub const BUFSIZ: u32 = 1024;
pub const SEEK_SET: u32 = 0;
pub const SEEK_CUR: u32 = 1;
pub const SEEK_END: u32 = 2;
pub const _IONBF: u32 = 0;
pub const _IOLBF: u32 = 1;
pub const _IOFBF: u32 = 2;
pub const FILENAME_MAX: u32 = 4096;
pub const FOPEN_MAX: u32 = 4096;
pub const L_tmpnam: u32 = 4096;
pub const TMP_MAX: u32 = 2147483647;
pub const _PRINTF_NAN_LEN_MAX: u32 = 4;
pub const __STDC_VERSION_UCHAR_H__: i64 = 202311;
pub const __STDC_VERSION_WCHAR_H__: i64 = 202311;
pub const KABI_KEY_ESC: u32 = 27;
pub const KABI_KEY_BACKSPACE: u32 = 8;
pub const KABI_KEY_TAB: u32 = 9;
pub const KABI_KEY_ENTER: u32 = 10;
pub const KABI_KEY_UP: u32 = 1114112;
pub const KABI_KEY_DOWN: u32 = 1114113;
pub const KABI_KEY_LEFT: u32 = 1114114;
pub const KABI_KEY_RIGHT: u32 = 1114115;
pub const KABI_KEY_HOME: u32 = 1114116;
pub const KABI_KEY_END: u32 = 1114117;
pub const KABI_KEY_PGUP: u32 = 1114118;
pub const KABI_KEY_PGDN: u32 = 1114119;
pub const KABI_KEY_INSERT: u32 = 1114120;
pub const KABI_KEY_DELETE: u32 = 1114121;
pub const KABI_KEY_F1: u32 = 1114122;
pub const KABI_KEY_F2: u32 = 1114123;
pub const KABI_KEY_F3: u32 = 1114124;
pub const KABI_KEY_F4: u32 = 1114125;
pub const KABI_KEY_F5: u32 = 1114126;
pub const KABI_KEY_F6: u32 = 1114127;
pub const KABI_KEY_F7: u32 = 1114128;
pub const KABI_KEY_F8: u32 = 1114129;
pub const KABI_KEY_F9: u32 = 1114130;
pub const KABI_KEY_F10: u32 = 1114131;
pub const KABI_KEY_F11: u32 = 1114132;
pub const KABI_KEY_F12: u32 = 1114133;
pub const KABI_KEY_F13: u32 = 1114134;
pub const KABI_KEY_F14: u32 = 1114135;
pub const KABI_KEY_F15: u32 = 1114136;
pub const KABI_KEY_F16: u32 = 1114137;
pub const KABI_KEY_F17: u32 = 1114138;
pub const KABI_KEY_F18: u32 = 1114139;
pub const KABI_KEY_F19: u32 = 1114140;
pub const KABI_KEY_F20: u32 = 1114141;
pub const KABI_KEY_F21: u32 = 1114142;
pub const KABI_KEY_F22: u32 = 1114143;
pub const KABI_KEY_F23: u32 = 1114144;
pub const KABI_KEY_F24: u32 = 1114145;
pub const KABI_KEY_LSHIFT: u32 = 1114146;
pub const KABI_KEY_RSHIFT: u32 = 1114147;
pub const KABI_KEY_LCTRL: u32 = 1114148;
pub const KABI_KEY_RCTRL: u32 = 1114149;
pub const KABI_KEY_LALT: u32 = 1114150;
pub const KABI_KEY_RALT: u32 = 1114151;
pub const KABI_KEY_SUPER: u32 = 1114152;
pub const KABI_KEY_CAPS: u32 = 1114153;
pub const KABI_KEY_NUM_LOCK: u32 = 1114154;
pub const KABI_KEY_SCROLL_LOCK: u32 = 1114155;
pub const KABI_KEY_MENU: u32 = 1114156;
pub const KABI_KEY_PRINT_SCREEN: u32 = 1114157;
pub const KABI_KEY_PAUSE: u32 = 1114158;
pub const KABI_KEY_HANKAKU_ZENKAKU: u32 = 1114159;
pub const KABI_KEY_KANA: u32 = 1114160;
pub const KABI_KEY_HENKAN: u32 = 1114161;
pub const KABI_KEY_MUHENKAN: u32 = 1114162;
pub const KABI_KEY_LANG1: u32 = 1114163;
pub const KABI_KEY_LANG2: u32 = 1114164;
pub const KABI_KEY_VOLUME_UP: u32 = 1114165;
pub const KABI_KEY_VOLUME_DOWN: u32 = 1114166;
pub const KABI_KEY_MUTE: u32 = 1114167;
pub const KABI_KEY_PLAY_PAUSE: u32 = 1114168;
pub const KABI_KEY_STOP: u32 = 1114169;
pub const KABI_KEY_NEXT_TRACK: u32 = 1114170;
pub const KABI_KEY_PREVIOUS_TRACK: u32 = 1114171;
pub const KABI_KEY_EJECT: u32 = 1114172;
pub const KABI_KEY_BRIGHTNESS_UP: u32 = 1114173;
pub const KABI_KEY_BRIGHTNESS_DOWN: u32 = 1114174;
pub const KABI_KEY_POWER: u32 = 1114175;
pub const KABI_KEY_SLEEP: u32 = 1114176;
pub const KABI_KEY_BROWSER_HOME: u32 = 1114177;
pub const KABI_KEY_BROWSER_BACK: u32 = 1114178;
pub const KABI_KEY_BROWSER_FORWARD: u32 = 1114179;
pub const KABI_KEY_BROWSER_REFRESH: u32 = 1114180;
pub const KABI_KEY_BROWSER_STOP: u32 = 1114181;
pub const KABI_KEY_BROWSER_SEARCH: u32 = 1114182;
pub const KABI_KEY_BROWSER_BOOKMARKS: u32 = 1114183;
pub const KABI_KEY_CALCULATOR: u32 = 1114184;
pub const KABI_KEY_MAIL: u32 = 1114185;
pub const KABI_KEY_UNKNOWN: u32 = 1179647;
pub const KABI_EV_NONE: u32 = 0;
pub const KABI_EV_KEY: u32 = 1;
pub const KABI_EV_MOUSE_MOVE: u32 = 2;
pub const KABI_EV_MOUSE_DOWN: u32 = 3;
pub const KABI_EV_MOUSE_UP: u32 = 4;
pub const KABI_EV_CLOSE: u32 = 5;
pub const KABI_EV_FOCUS: u32 = 6;
pub const KABI_EV_UNFOCUS: u32 = 7;
pub const KABI_EV_WHEEL: u32 = 8;
pub const KABI_EV_RESIZE: u32 = 9;
pub const KABI_EV_FRAME: u32 = 10;
pub const KABI_EV_DIRECT: u32 = 11;
pub const KABI_EV_SURFACE: u32 = 12;
pub const KABI_EV_INPUT_LOST: u32 = 13;
pub const KABI_EV_MOUSE_LEAVE: u32 = 14;
pub const KABI_EV_HOTKEY: u32 = 15;
pub const KABI_EV_TOUCH: u32 = 16;
pub const KABI_EV_PEN: u32 = 17;
pub const KABI_EV_POINTER_LOCK: u32 = 18;
pub const KABI_EV_SCALE: u32 = 19;
pub const KABI_EV_SURFACE_ADAPTER: u32 = 20;
pub const KABI_POINTER_DEFAULT: u32 = 0;
pub const KABI_POINTER_NONE: u32 = 1;
pub const KABI_POINTER_CONTEXT_MENU: u32 = 2;
pub const KABI_POINTER_HELP: u32 = 3;
pub const KABI_POINTER_POINTER: u32 = 4;
pub const KABI_POINTER_PROGRESS: u32 = 5;
pub const KABI_POINTER_WAIT: u32 = 6;
pub const KABI_POINTER_CELL: u32 = 7;
pub const KABI_POINTER_CROSSHAIR: u32 = 8;
pub const KABI_POINTER_TEXT: u32 = 9;
pub const KABI_POINTER_VERTICAL_TEXT: u32 = 10;
pub const KABI_POINTER_ALIAS: u32 = 11;
pub const KABI_POINTER_COPY: u32 = 12;
pub const KABI_POINTER_MOVE: u32 = 13;
pub const KABI_POINTER_NO_DROP: u32 = 14;
pub const KABI_POINTER_NOT_ALLOWED: u32 = 15;
pub const KABI_POINTER_GRAB: u32 = 16;
pub const KABI_POINTER_GRABBING: u32 = 17;
pub const KABI_POINTER_E_RESIZE: u32 = 18;
pub const KABI_POINTER_N_RESIZE: u32 = 19;
pub const KABI_POINTER_NE_RESIZE: u32 = 20;
pub const KABI_POINTER_NW_RESIZE: u32 = 21;
pub const KABI_POINTER_S_RESIZE: u32 = 22;
pub const KABI_POINTER_SE_RESIZE: u32 = 23;
pub const KABI_POINTER_SW_RESIZE: u32 = 24;
pub const KABI_POINTER_W_RESIZE: u32 = 25;
pub const KABI_POINTER_EW_RESIZE: u32 = 26;
pub const KABI_POINTER_NS_RESIZE: u32 = 27;
pub const KABI_POINTER_NESW_RESIZE: u32 = 28;
pub const KABI_POINTER_NWSE_RESIZE: u32 = 29;
pub const KABI_POINTER_COL_RESIZE: u32 = 30;
pub const KABI_POINTER_ROW_RESIZE: u32 = 31;
pub const KABI_POINTER_ALL_SCROLL: u32 = 32;
pub const KABI_POINTER_ZOOM_IN: u32 = 33;
pub const KABI_POINTER_ZOOM_OUT: u32 = 34;
pub const KABI_POINTER_SHAPES: u32 = 35;
pub const SND_SINE: u32 = 0;
pub const SND_SQUARE: u32 = 1;
pub const SND_TRIANGLE: u32 = 2;
pub const SND_SAW: u32 = 3;
pub const SND_NOISE: u32 = 4;
pub const thrd_success: u32 = 0;
pub const thrd_nomem: u32 = 1;
pub const thrd_timedout: u32 = 2;
pub const thrd_busy: u32 = 3;
pub const thrd_error: u32 = 4;
pub const mtx_plain: u32 = 1;
pub const mtx_recursive: u32 = 2;
pub const mtx_timed: u32 = 4;
pub type wchar_t = crate::c_int;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct max_align_t {
    pub __clang_max_align_nonce1: crate::c_longlong,
    pub __clang_max_align_nonce2: u128,
}
impl Default for max_align_t {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<max_align_t>() == 32 && ::core::mem::align_of::<max_align_t>() == 16);
pub type int_least64_t = i64;
pub type uint_least64_t = u64;
pub type int_fast64_t = i64;
pub type uint_fast64_t = u64;
pub type int_least32_t = i32;
pub type uint_least32_t = u32;
pub type int_fast32_t = i32;
pub type uint_fast32_t = u32;
pub type int_least16_t = i16;
pub type uint_least16_t = u16;
pub type int_fast16_t = i16;
pub type uint_fast16_t = u16;
pub type int_least8_t = i8;
pub type uint_least8_t = u8;
pub type int_fast8_t = i8;
pub type uint_fast8_t = u8;
pub type intmax_t = crate::c_long;
pub type uintmax_t = crate::c_ulong;
pub type kabi_key_usage = crate::c_uint;
pub const KABI_USAGE_NONE: kabi_key_usage = 0;
pub const KABI_USAGE_FIRST: kabi_key_usage = 458756;
pub const KABI_USAGE_T: kabi_key_usage = 458775;
pub const KABI_USAGE_ENTER: kabi_key_usage = 458792;
pub const KABI_USAGE_ESC: kabi_key_usage = 458793;
pub const KABI_USAGE_BACKSPACE: kabi_key_usage = 458794;
pub const KABI_USAGE_TAB: kabi_key_usage = 458795;
pub const KABI_USAGE_SPACE: kabi_key_usage = 458796;
pub const KABI_USAGE_CAPS_LOCK: kabi_key_usage = 458809;
pub const KABI_USAGE_F1: kabi_key_usage = 458810;
pub const KABI_USAGE_F4: kabi_key_usage = 458813;
pub const KABI_USAGE_F12: kabi_key_usage = 458821;
pub const KABI_USAGE_PRINT_SCREEN: kabi_key_usage = 458822;
pub const KABI_USAGE_SCROLL_LOCK: kabi_key_usage = 458823;
pub const KABI_USAGE_PAUSE: kabi_key_usage = 458824;
pub const KABI_USAGE_NUM_LOCK: kabi_key_usage = 458835;
pub const KABI_USAGE_F13: kabi_key_usage = 458856;
pub const KABI_USAGE_F24: kabi_key_usage = 458867;
pub const KABI_USAGE_LEFT_CTRL: kabi_key_usage = 458976;
pub const KABI_USAGE_LEFT_SHIFT: kabi_key_usage = 458977;
pub const KABI_USAGE_LEFT_ALT: kabi_key_usage = 458978;
pub const KABI_USAGE_LEFT_GUI: kabi_key_usage = 458979;
pub const KABI_USAGE_RIGHT_CTRL: kabi_key_usage = 458980;
pub const KABI_USAGE_RIGHT_SHIFT: kabi_key_usage = 458981;
pub const KABI_USAGE_RIGHT_ALT: kabi_key_usage = 458982;
pub const KABI_USAGE_RIGHT_GUI: kabi_key_usage = 458983;
pub type kabi_key_layout = crate::c_uint;
pub const KABI_LAYOUT_US: kabi_key_layout = 0;
pub const KABI_LAYOUT_JIS: kabi_key_layout = 1;
pub const KABI_LAYOUT_UK: kabi_key_layout = 2;
pub const KABI_LAYOUT_DE: kabi_key_layout = 3;
pub const KABI_LAYOUT_FR: kabi_key_layout = 4;
pub const KABI_LAYOUT_ES: kabi_key_layout = 5;
pub const KABI_LAYOUT_DVORAK: kabi_key_layout = 6;
pub const KABI_LAYOUT_COLEMAK: kabi_key_layout = 7;
pub const KABI_LAYOUT_COUNT: kabi_key_layout = 8;
pub type kabi_contact_phase = crate::c_uint;
pub const KABI_PHASE_DOWN: kabi_contact_phase = 1;
pub const KABI_PHASE_MOVE: kabi_contact_phase = 2;
pub const KABI_PHASE_UP: kabi_contact_phase = 3;
pub const KABI_PHASE_CANCEL: kabi_contact_phase = 4;
pub const KABI_PHASE_HOVER: kabi_contact_phase = 5;
pub const KABI_PHASE_ENTER: kabi_contact_phase = 6;
pub const KABI_PHASE_LEAVE: kabi_contact_phase = 7;
pub type kabi_contact_tool = crate::c_uint;
pub const KABI_TOOL_FINGER: kabi_contact_tool = 1;
pub const KABI_TOOL_PALM: kabi_contact_tool = 2;
pub const KABI_TOOL_PEN: kabi_contact_tool = 3;
pub const KABI_TOOL_ERASER: kabi_contact_tool = 4;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_contact {
    pub contact: u32,
    pub phase: u8,
    pub tool: u8,
    pub pressure: u16,
    pub tilt_x: i16,
    pub tilt_y: i16,
    pub twist: u16,
    pub width: u16,
    pub height: u16,
    pub x_frac: u16,
    pub y_frac: u16,
}
impl Default for kabi_contact {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_contact>() == 24 && ::core::mem::align_of::<kabi_contact>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_input_device_info {
    pub size: u32,
    pub device: u32,
    pub kinds: u32,
    pub flags: u32,
    pub vendor: u32,
    pub product: u32,
    pub counts_per_inch_x: u32,
    pub counts_per_inch_y: u32,
    pub surface_um_x: u32,
    pub surface_um_y: u32,
    pub contacts_max: u32,
    pub reports_per_second: u32,
    pub id_length: u32,
    pub name_length: u32,
}
impl Default for kabi_input_device_info {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_input_device_info>() == 56 && ::core::mem::align_of::<kabi_input_device_info>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_hid_device_info {
    pub bytes: u32,
    pub vendor: u32,
    pub product: u32,
    pub version: u32,
    pub transport: u32,
    pub descriptor_bytes: u32,
    pub descriptor: *const u8,
    pub reports_per_second: u32,
    pub location_bytes: u32,
    pub location: *const crate::c_char,
}
impl Default for kabi_hid_device_info {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_hid_device_info>() == 48 && ::core::mem::align_of::<kabi_hid_device_info>() == 8);
pub type kabi_hid_report_type = crate::c_uint;
pub const KABI_HID_REPORT_INPUT: kabi_hid_report_type = 1;
pub const KABI_HID_REPORT_OUTPUT: kabi_hid_report_type = 2;
pub const KABI_HID_REPORT_FEATURE: kabi_hid_report_type = 3;
pub type kabi_hid_request_kind = crate::c_uint;
pub const KABI_HID_REQUEST_START: kabi_hid_request_kind = 1;
pub const KABI_HID_REQUEST_STOP: kabi_hid_request_kind = 2;
pub const KABI_HID_REQUEST_GET_REPORT: kabi_hid_request_kind = 3;
pub const KABI_HID_REQUEST_SET_REPORT: kabi_hid_request_kind = 4;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_hid_request {
    pub bytes: u32,
    pub kind: u32,
    pub number: u64,
    pub type_: u32,
    pub id: u32,
    pub size: u32,
    pub reserved: u32,
}
impl Default for kabi_hid_request {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_hid_request>() == 32 && ::core::mem::align_of::<kabi_hid_request>() == 8);
pub type kabi_input_event_kind = crate::c_uint;
pub const KABI_INPUT_EV_KEY: kabi_input_event_kind = 1;
pub const KABI_INPUT_EV_MOTION: kabi_input_event_kind = 2;
pub const KABI_INPUT_EV_POSITION: kabi_input_event_kind = 3;
pub const KABI_INPUT_EV_CONTACT: kabi_input_event_kind = 4;
pub const KABI_INPUT_EV_DEVICES: kabi_input_event_kind = 5;
pub const KABI_INPUT_EV_RESUMED: kabi_input_event_kind = 6;
pub type kabi_class = crate::c_uint;
pub const KABI_CLASS_USER: kabi_class = 0;
pub const KABI_CLASS_ADMIN: kabi_class = 1;
pub const KABI_CLASS_SYSTEM: kabi_class = 2;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_identity {
    pub user: u32,
    pub session: u32,
    pub cls: u32,
    pub reserved: u32,
    pub program: u64,
}
impl Default for kabi_identity {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_identity>() == 24 && ::core::mem::align_of::<kabi_identity>() == 8);
pub type kabi_cap = crate::c_uint;
pub const KABI_CAP_ROOT: kabi_cap = 0;
pub const KABI_CAP_SERVICE_ROOT: kabi_cap = 1;
pub const KABI_CAP_IDENTITY_GRANT: kabi_cap = 2;
pub const KABI_CAP_HAL_CLAIM: kabi_cap = 3;
pub const KABI_CAP_HAL_CLAIM_UNISOLATED: kabi_cap = 4;
pub const KABI_CAP_POWER: kabi_cap = 5;
pub const KABI_CAP_SCREEN_READ: kabi_cap = 6;
pub const KABI_CAP_SETTINGS_APPLY: kabi_cap = 7;
pub const KABI_CAP_STORE_PRIVATE: kabi_cap = 8;
pub const KABI_CAP_SHELL: kabi_cap = 9;
pub const KABI_CAP_NETWORK: kabi_cap = 10;
pub const KABI_CAP_CLOCK: kabi_cap = 11;
pub const KABI_CAP_DISPLAY: kabi_cap = 12;
pub const KABI_CAP_AUDIO_DEVICE: kabi_cap = 13;
pub const KABI_CAP_COMPOSITOR: kabi_cap = 15;
pub const KABI_CAP_REALTIME_SCHEDULE: kabi_cap = 16;
pub const KABI_CAP_EXECUTE: kabi_cap = 17;
pub const KABI_CAP_GENERATION: kabi_cap = 18;
pub const KABI_CAP_COUNT: kabi_cap = 19;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_image_range {
    pub address: u64,
    pub bytes: u64,
}
impl Default for kabi_image_range {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_image_range>() == 16 && ::core::mem::align_of::<kabi_image_range>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_image {
    pub base: u64,
    pub span: u64,
    pub entry: u64,
    pub init: kabi_image_range,
    pub fini: kabi_image_range,
    pub tls: kabi_image_range,
    pub tls_bytes: u64,
    pub tls_align: u64,
    pub unwind_index: kabi_image_range,
    pub unwind: kabi_image_range,
    pub tls_offset: i64,
    pub tls_number: u32,
    pub flags: u32,
}
impl Default for kabi_image {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_image>() == 136 && ::core::mem::align_of::<kabi_image>() == 8);
pub type kabi_link_reason = crate::c_uint;
pub const KABI_LINK_PROVIDER: kabi_link_reason = 1;
pub const KABI_LINK_VERSION: kabi_link_reason = 2;
pub const KABI_LINK_SYMBOL: kabi_link_reason = 3;
pub const KABI_LINK_CYCLE: kabi_link_reason = 4;
pub const KABI_LINK_SINGLE: kabi_link_reason = 5;
pub const KABI_LINK_REPLACEMENT: kabi_link_reason = 6;
pub const KABI_LINK_ABI: kabi_link_reason = 7;
pub const KABI_LINK_KIND: kabi_link_reason = 8;
pub const KABI_LINK_CONFLICT: kabi_link_reason = 9;
pub const KABI_LINK_RUNTIME: kabi_link_reason = 10;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_link_failure {
    pub reason: u32,
    pub major: u32,
    pub minor: u32,
    pub reserved: u32,
    pub image: [crate::c_char; 128],
    pub provider: [crate::c_char; 128],
    pub symbol: [crate::c_char; 256],
}
impl Default for kabi_link_failure {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_link_failure>() == 528 && ::core::mem::align_of::<kabi_link_failure>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_package_hash {
    pub bytes: [u8; 32],
}
impl Default for kabi_package_hash {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_package_hash>() == 32 && ::core::mem::align_of::<kabi_package_hash>() == 1);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_generation_item {
    pub document: kabi_package_hash,
    pub number: u64,
}
impl Default for kabi_generation_item {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_generation_item>() == 40 && ::core::mem::align_of::<kabi_generation_item>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_entry {
    pub name: [crate::c_char; 256],
    pub kind: u32,
    pub modified_ns: u32,
    pub size: u64,
    pub modified: i64,
    pub id: u64,
    pub owner: u32,
    pub reserved: u32,
}
impl Default for kabi_entry {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_entry>() == 296 && ::core::mem::align_of::<kabi_entry>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_store_space {
    pub bytes: u64,
    pub used: u64,
    pub available: u64,
    pub block: u32,
    pub reserved: u32,
    pub reason: u32,
    pub error: i32,
}
impl Default for kabi_store_space {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_store_space>() == 40 && ::core::mem::align_of::<kabi_store_space>() == 8);
pub type kabi_store_reason = crate::c_uint;
pub const KABI_STORE_REASON_NONE: kabi_store_reason = 0;
pub const KABI_STORE_REASON_MEDIUM: kabi_store_reason = 1;
pub const KABI_STORE_REASON_MEDIUM_LATER: kabi_store_reason = 2;
pub const KABI_STORE_REASON_SMALLER: kabi_store_reason = 3;
pub const KABI_STORE_REASON_PREPARE: kabi_store_reason = 4;
pub const KABI_STORE_REASON_WRITE: kabi_store_reason = 5;
pub const KABI_STORE_REASON_UNFINISHED: kabi_store_reason = 6;
pub const KABI_STORE_REASON_RULE: kabi_store_reason = 7;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_channel_message {
    pub attached: i32,
    pub reserved: u32,
    pub sender_app: u64,
}
impl Default for kabi_channel_message {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_channel_message>() == 16 && ::core::mem::align_of::<kabi_channel_message>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_launch {
    pub arguments: *const *const crate::c_char,
    pub environment: *const *const crate::c_char,
    pub handles: *const i32,
    pub argument_count: u32,
    pub environment_count: u32,
    pub handle_count: u32,
    pub flags: u32,
    pub folder: *const crate::c_char,
    pub input: i32,
    pub output: i32,
    pub log: i32,
    pub terminal: u32,
    pub interrupts: i32,
    pub identity_grant: i32,
    pub identity: *const kabi_identity,
    pub pinnable: u64,
    pub table: i32,
}
impl Default for kabi_launch {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_launch>() == 96 && ::core::mem::align_of::<kabi_launch>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_app_info {
    pub threads: u32,
    pub waiting: u32,
    pub main_state: u32,
    pub program: [crate::c_char; 32],
}
impl Default for kabi_app_info {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_app_info>() == 44 && ::core::mem::align_of::<kabi_app_info>() == 4);
pub type kabi_fault_kind = crate::c_uint;
pub const KABI_FAULT_RETRY: kabi_fault_kind = 1;
pub const KABI_FAULT_ZERO: kabi_fault_kind = 2;
pub const KABI_FAULT_IMAGE: kabi_fault_kind = 3;
pub const KABI_FAULT_SHARED: kabi_fault_kind = 4;
pub const KABI_FAULT_REFUSED: kabi_fault_kind = 5;
pub const KABI_FAULT_NO_MEMORY: kabi_fault_kind = 6;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_fault_counts {
    pub kinds: [u64; 6],
    pub made: u64,
    pub mapped: u64,
    pub waited: u64,
    pub ns: u64,
}
impl Default for kabi_fault_counts {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_fault_counts>() == 80 && ::core::mem::align_of::<kabi_fault_counts>() == 8);
pub type kabi_launch_stage = crate::c_uint;
pub const KABI_LAUNCH_REQUESTED: kabi_launch_stage = 1;
pub const KABI_LAUNCH_OPENED: kabi_launch_stage = 2;
pub const KABI_LAUNCH_PLACED: kabi_launch_stage = 3;
pub const KABI_LAUNCH_STARTED: kabi_launch_stage = 4;
pub const KABI_LAUNCH_ENDED: kabi_launch_stage = 5;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_app_stats {
    pub bytes: u32,
    pub reserved: u32,
    pub stage_ns: [u64; 5],
    pub faults: kabi_fault_counts,
    pub private_pages: u64,
    pub shared_pages: u64,
    pub first_private_pages: u64,
    pub first_shared_pages: u64,
}
impl Default for kabi_app_stats {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_app_stats>() == 160 && ::core::mem::align_of::<kabi_app_stats>() == 8);
pub type kabi_app_end_kind = crate::c_uint;
pub const KABI_APP_END_EXITED: kabi_app_end_kind = 1;
pub const KABI_APP_END_ABORTED: kabi_app_end_kind = 2;
pub const KABI_APP_END_FAULT: kabi_app_end_kind = 3;
pub const KABI_APP_END_RESOURCE: kabi_app_end_kind = 4;
pub const KABI_APP_END_FOREIGN_CALL: kabi_app_end_kind = 5;
pub const KABI_APP_END_STOPPED: kabi_app_end_kind = 6;
pub type kabi_app_resource = crate::c_uint;
pub const KABI_APP_RESOURCE_STACK: kabi_app_resource = 1;
pub const KABI_APP_RESOURCE_MEMORY: kabi_app_resource = 2;
pub type kabi_app_region = crate::c_uint;
pub const KABI_APP_REGION_IMAGE: kabi_app_region = 1;
pub const KABI_APP_REGION_STACK: kabi_app_region = 2;
pub const KABI_APP_REGION_SHARED: kabi_app_region = 3;
pub const KABI_APP_REGION_RESERVED: kabi_app_region = 4;
pub type kabi_app_stop_reason = crate::c_uint;
pub const KABI_APP_STOP_ASKED: kabi_app_stop_reason = 1;
pub const KABI_APP_STOP_SESSION: kabi_app_stop_reason = 2;
pub const KABI_APP_STOP_POWER: kabi_app_stop_reason = 3;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_app_place {
    pub thread: i64,
    pub rip: u64,
    pub cpu: u32,
    pub reserved: u32,
}
impl Default for kabi_app_place {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_app_place>() == 24 && ::core::mem::align_of::<kabi_app_place>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_app_exited {
    pub code: i32,
    pub reserved: u32,
}
impl Default for kabi_app_exited {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_app_exited>() == 8 && ::core::mem::align_of::<kabi_app_exited>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_app_aborted {
    pub thread: i64,
    pub from: u64,
}
impl Default for kabi_app_aborted {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_app_aborted>() == 16 && ::core::mem::align_of::<kabi_app_aborted>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_app_fault {
    pub at: kabi_app_place,
    pub address: u64,
    pub error: u64,
    pub vector: u32,
    pub reserved: u32,
}
impl Default for kabi_app_fault {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_app_fault>() == 48 && ::core::mem::align_of::<kabi_app_fault>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_app_resource_end {
    pub at: kabi_app_place,
    pub address: u64,
    pub resource: u32,
    pub region: u32,
}
impl Default for kabi_app_resource_end {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_app_resource_end>() == 40 && ::core::mem::align_of::<kabi_app_resource_end>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_app_foreign_call {
    pub at: kabi_app_place,
    pub call: u64,
}
impl Default for kabi_app_foreign_call {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_app_foreign_call>() == 32 && ::core::mem::align_of::<kabi_app_foreign_call>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_app_stopped {
    pub reason: u32,
    pub reserved: u32,
    pub by_app: i64,
    pub by: kabi_identity,
    pub asked_app: i64,
    pub by_program: [crate::c_char; 32],
}
impl Default for kabi_app_stopped {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_app_stopped>() == 80 && ::core::mem::align_of::<kabi_app_stopped>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_app_end {
    pub kind: u32,
    pub reserved: u32,
    pub anon1: kabi_app_end_anon1,
}
impl Default for kabi_app_end {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_app_end>() == 88 && ::core::mem::align_of::<kabi_app_end>() == 8);
#[repr(C)]
#[derive(Copy, Clone)]
pub union kabi_app_end_anon1 {
    pub exited: kabi_app_exited,
    pub aborted: kabi_app_aborted,
    pub fault: kabi_app_fault,
    pub resource: kabi_app_resource_end,
    pub foreign_call: kabi_app_foreign_call,
    pub stopped: kabi_app_stopped,
}
impl Default for kabi_app_end_anon1 {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
impl ::core::fmt::Debug for kabi_app_end_anon1 {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.write_str("kabi_app_end_anon1")
    }
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_event {
    pub token: u64,
    pub events: u32,
    pub reserved: u32,
    pub time_ns: u64,
}
impl Default for kabi_event {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_event>() == 24 && ::core::mem::align_of::<kabi_event>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_code_segment {
    pub offset: u64,
    pub bytes: u64,
    pub content: *const crate::c_void,
    pub content_bytes: u64,
    pub kind: u32,
    pub reserved: u32,
}
impl Default for kabi_code_segment {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_code_segment>() == 40 && ::core::mem::align_of::<kabi_code_segment>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_code_table {
    pub offset: u64,
    pub bytes: u64,
}
impl Default for kabi_code_table {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_code_table>() == 16 && ::core::mem::align_of::<kabi_code_table>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_code_install {
    pub segments: *const kabi_code_segment,
    pub segment_count: u64,
    pub faults: kabi_code_table,
    pub unwind: kabi_code_table,
    pub entries: kabi_code_table,
    pub names: kabi_code_table,
    pub text: kabi_code_table,
}
impl Default for kabi_code_install {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_code_install>() == 96 && ::core::mem::align_of::<kabi_code_install>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_procinfo {
    pub thread: crate::c_int,
    pub launcher: crate::c_int,
    pub state: crate::c_int,
    pub first: crate::c_int,
    pub name: [crate::c_char; 32],
    pub cpu_ns: u64,
    pub mem_kb: u64,
    pub start_ns: u64,
    pub app: crate::c_int,
    pub user: u32,
    pub session: u32,
    pub cls: u32,
}
impl Default for kabi_procinfo {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_procinfo>() == 88 && ::core::mem::align_of::<kabi_procinfo>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_sysinfo {
    pub total_mem: u64,
    pub free_mem: u64,
    pub heap_used: u64,
    pub uptime_ns: u64,
    pub ntasks: crate::c_int,
    pub fb_w: u32,
    pub fb_h: u32,
    pub cpu: [crate::c_char; 64],
    pub os: [crate::c_char; 64],
}
impl Default for kabi_sysinfo {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_sysinfo>() == 176 && ::core::mem::align_of::<kabi_sysinfo>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_thread_stats {
    pub bytes: u32,
    pub sched_class: u32,
    pub cpu_ns: u64,
    pub dl_throttles: u64,
    pub dl_period_ns: u64,
    pub dl_reserve_ns: u64,
}
impl Default for kabi_thread_stats {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_thread_stats>() == 40 && ::core::mem::align_of::<kabi_thread_stats>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_cpuinfo {
    pub version: u32,
    pub detected_cpus: u32,
    pub online_cpus: u32,
    pub worker_cpus: u32,
    pub scheduler_cpus: u32,
    pub flags: u32,
    pub parallel_jobs: u64,
    pub worker_chunks: u64,
}
impl Default for kabi_cpuinfo {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_cpuinfo>() == 40 && ::core::mem::align_of::<kabi_cpuinfo>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_cpu_interrupts {
    pub stray: u64,
    pub unused_source: u64,
    pub send_unaccepted: u64,
    pub receive_unaccepted: u64,
    pub illegal_vector: u64,
    pub illegal_register: u64,
}
impl Default for kabi_cpu_interrupts {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_cpu_interrupts>() == 48 && ::core::mem::align_of::<kabi_cpu_interrupts>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_acpi_value {
    pub type_: u32,
    pub length: u32,
    pub value: u64,
}
impl Default for kabi_acpi_value {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_acpi_value>() == 16 && ::core::mem::align_of::<kabi_acpi_value>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_hal_acpi_notify {
    pub value: u64,
    pub lost: u64,
}
impl Default for kabi_hal_acpi_notify {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_hal_acpi_notify>() == 16 && ::core::mem::align_of::<kabi_hal_acpi_notify>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_device_call {
    pub op: u32,
    pub reserved: u32,
    pub in_: *const crate::c_void,
    pub in_size: u64,
    pub out: *mut crate::c_void,
    pub out_size: u64,
    pub used: u64,
}
impl Default for kabi_device_call {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_device_call>() == 48 && ::core::mem::align_of::<kabi_device_call>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_pager_fault {
    pub offset: u64,
    pub access: u32,
    pub app: u32,
}
impl Default for kabi_pager_fault {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_pager_fault>() == 16 && ::core::mem::align_of::<kabi_pager_fault>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_pager_supply {
    pub offset: u64,
    pub bytes: u64,
    pub source_offset: u64,
    pub source: i32,
    pub access: u32,
}
impl Default for kabi_pager_supply {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_pager_supply>() == 32 && ::core::mem::align_of::<kabi_pager_supply>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_shared_range {
    pub shared: i32,
    pub reserved: u32,
    pub offset: u64,
    pub bytes: u64,
}
impl Default for kabi_shared_range {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_shared_range>() == 24 && ::core::mem::align_of::<kabi_shared_range>() == 8);
pub type kabi_power_stage = crate::c_uint;
pub const KABI_POWER_IDLE: kabi_power_stage = 0;
pub const KABI_POWER_CLOSING: kabi_power_stage = 1;
pub const KABI_POWER_CANCELLED: kabi_power_stage = 2;
pub const KABI_POWER_STOPPING: kabi_power_stage = 3;
pub const KABI_POWER_SAVING: kabi_power_stage = 4;
pub const KABI_POWER_REFUSED: kabi_power_stage = 5;
pub const KABI_POWER_FAILED: kabi_power_stage = 6;
pub const KABI_POWER_DEVICE_LOST: kabi_power_stage = 7;
pub const KABI_POWER_AWAKE: kabi_power_stage = 8;
pub const KABI_POWER_PROTECTING: kabi_power_stage = 9;
pub type kabi_power_reason = crate::c_uint;
pub const KABI_POWER_REASON_NONE: kabi_power_reason = 0;
pub const KABI_POWER_REASON_IOMMU: kabi_power_reason = 1;
pub const KABI_POWER_REASON_NO_S3: kabi_power_reason = 2;
pub const KABI_POWER_REASON_NO_WAKE_PAGE: kabi_power_reason = 3;
pub const KABI_POWER_REASON_DEVICE: kabi_power_reason = 4;
pub const KABI_POWER_REASON_DEVICE_BUSY: kabi_power_reason = 5;
pub const KABI_POWER_REASON_DEVICE_STUCK: kabi_power_reason = 6;
pub const KABI_POWER_REASON_APP_DRIVER: kabi_power_reason = 7;
pub const KABI_POWER_REASON_DISK_FLUSH: kabi_power_reason = 8;
pub const KABI_POWER_REASON_CPU_STOP: kabi_power_reason = 9;
pub const KABI_POWER_REASON_FIRMWARE: kabi_power_reason = 10;
pub const KABI_POWER_REASON_NOT_ON_DISK: kabi_power_reason = 11;
pub const KABI_POWER_REASON_NO_MEMORY: kabi_power_reason = 12;
pub const KABI_POWER_REASON_NO_SPACE: kabi_power_reason = 13;
pub const KABI_POWER_REASON_IMAGE_TOO_LARGE: kabi_power_reason = 14;
pub const KABI_POWER_REASON_STORE_WRITE: kabi_power_reason = 15;
pub const KABI_POWER_REASON_NO_SEAL: kabi_power_reason = 16;
pub const KABI_POWER_REASON_READ_ONLY: kabi_power_reason = 17;
pub const KABI_POWER_REASON_HEAT_HOT: kabi_power_reason = 18;
pub const KABI_POWER_REASON_HEAT_CRITICAL: kabi_power_reason = 19;
pub const KABI_POWER_REASON_BATTERY_CRITICAL: kabi_power_reason = 20;
pub const KABI_POWER_REASON_HEAT_WARM: kabi_power_reason = 21;
pub const KABI_POWER_REASON_COUNT: kabi_power_reason = 22;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_power_state {
    pub serial: u64,
    pub stage: u32,
    pub action: u32,
    pub reason: u32,
    pub forceable: u32,
    pub can_sleep: u32,
    pub can_hibernate: u32,
    pub detail: [crate::c_char; 64],
}
impl Default for kabi_power_state {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_power_state>() == 96 && ::core::mem::align_of::<kabi_power_state>() == 8);
pub type kabi_power_cause = crate::c_uint;
pub const KABI_POWER_CAUSE_OWNER: kabi_power_cause = 0;
pub const KABI_POWER_CAUSE_HEAT_HOT: kabi_power_cause = 1;
pub const KABI_POWER_CAUSE_HEAT_CRITICAL: kabi_power_cause = 2;
pub const KABI_POWER_CAUSE_BATTERY_CRITICAL: kabi_power_cause = 3;
pub const KABI_POWER_CAUSE_HEAT_WARM: kabi_power_cause = 4;
pub const KABI_POWER_CAUSE_COUNT: kabi_power_cause = 5;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_power_events {
    pub button_presses: u64,
    pub sleep_button_presses: u64,
    pub lid_changes: u64,
    pub wakes: u64,
    pub asks: [u64; 5],
    pub last_wake_ns: u64,
    pub last_input_ns: u64,
    pub last_cause: u32,
    pub lid_present: u32,
    pub lid_closed: u32,
    pub can_sleep: u32,
    pub can_hibernate: u32,
}
impl Default for kabi_power_events {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_power_events>() == 112 && ::core::mem::align_of::<kabi_power_events>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_gui_event {
    pub type_: u32,
    pub device: u32,
    pub time_ns: u64,
    pub serial: u64,
    pub x: i32,
    pub y: i32,
    pub mods: u32,
    pub buttons: u32,
    pub clicks: u32,
    pub reserved: u32,
    pub anon1: kabi_gui_event_anon1,
}
impl Default for kabi_gui_event {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_gui_event>() == 72 && ::core::mem::align_of::<kabi_gui_event>() == 8);
#[repr(C)]
#[derive(Copy, Clone)]
pub union kabi_gui_event_anon1 {
    pub anon1: kabi_gui_event_anon1_anon1,
    pub anon2: kabi_gui_event_anon1_anon2,
    pub anon3: kabi_gui_event_anon1_anon3,
    pub touch: kabi_contact,
}
impl Default for kabi_gui_event_anon1 {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
impl ::core::fmt::Debug for kabi_gui_event_anon1 {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.write_str("kabi_gui_event_anon1")
    }
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_gui_event_anon1_anon1 {
    pub key: u32,
    pub usage: u32,
    pub layout: u32,
    pub pressed: u32,
    pub repeat: u32,
}
impl Default for kabi_gui_event_anon1_anon1 {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_gui_event_anon1_anon2 {
    pub wheel_x: i32,
    pub wheel_y: i32,
}
impl Default for kabi_gui_event_anon1_anon2 {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_gui_event_anon1_anon3 {
    pub dx: i32,
    pub dy: i32,
}
impl Default for kabi_gui_event_anon1_anon3 {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
pub type kabi_pixel_format = crate::c_uint;
pub const KABI_PIXEL_NONE: kabi_pixel_format = 0;
pub const KABI_PIXEL_XRGB8888: kabi_pixel_format = 1;
pub const KABI_PIXEL_ARGB8888: kabi_pixel_format = 2;
pub const KABI_PIXEL_XBGR8888: kabi_pixel_format = 3;
pub const KABI_PIXEL_ABGR8888: kabi_pixel_format = 4;
pub const KABI_PIXEL_XRGB2101010: kabi_pixel_format = 5;
pub const KABI_PIXEL_ARGB2101010: kabi_pixel_format = 6;
pub const KABI_PIXEL_XBGR2101010: kabi_pixel_format = 7;
pub const KABI_PIXEL_ABGR2101010: kabi_pixel_format = 8;
pub const KABI_PIXEL_RGBA16F: kabi_pixel_format = 9;
pub const KABI_PIXEL_FORMATS: kabi_pixel_format = 10;
pub type kabi_transfer = crate::c_uint;
pub const KABI_TRANSFER_SRGB: kabi_transfer = 0;
pub const KABI_TRANSFER_PQ: kabi_transfer = 1;
pub const KABI_TRANSFER_HLG: kabi_transfer = 2;
pub const KABI_TRANSFER_LINEAR: kabi_transfer = 3;
pub const KABI_TRANSFERS: kabi_transfer = 4;
pub type kabi_primaries = crate::c_uint;
pub const KABI_PRIMARIES_BT709: kabi_primaries = 0;
pub const KABI_PRIMARIES_DISPLAY_P3: kabi_primaries = 1;
pub const KABI_PRIMARIES_BT2020: kabi_primaries = 2;
pub const KABI_PRIMARIES_COUNT: kabi_primaries = 3;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_hdr_metadata {
    pub primary_x: [u16; 3],
    pub primary_y: [u16; 3],
    pub white_x: u16,
    pub white_y: u16,
    pub max_mastering: u16,
    pub min_mastering: u16,
    pub max_cll: u16,
    pub max_fall: u16,
}
impl Default for kabi_hdr_metadata {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_hdr_metadata>() == 24 && ::core::mem::align_of::<kabi_hdr_metadata>() == 2);
pub type kabi_connector = crate::c_uint;
pub const KABI_CONNECTOR_UNKNOWN: kabi_connector = 0;
pub const KABI_CONNECTOR_DISPLAYPORT: kabi_connector = 1;
pub const KABI_CONNECTOR_HDMI: kabi_connector = 2;
pub const KABI_CONNECTOR_EDP: kabi_connector = 3;
pub const KABI_CONNECTOR_USB_C: kabi_connector = 4;
pub const KABI_CONNECTOR_FIRMWARE: kabi_connector = 5;
pub type kabi_display_encoding = crate::c_uint;
pub const KABI_DISPLAY_ENCODING_DEVICE: kabi_display_encoding = 0;
pub const KABI_DISPLAY_ENCODING_RGB: kabi_display_encoding = 1;
pub const KABI_DISPLAY_ENCODING_YCBCR444: kabi_display_encoding = 2;
pub const KABI_DISPLAY_ENCODING_YCBCR422: kabi_display_encoding = 3;
pub const KABI_DISPLAY_ENCODING_YCBCR420: kabi_display_encoding = 4;
pub type kabi_display_range = crate::c_uint;
pub const KABI_DISPLAY_RANGE_FULL: kabi_display_range = 0;
pub const KABI_DISPLAY_RANGE_LIMITED: kabi_display_range = 1;
pub type kabi_display_panel_tech = crate::c_uint;
pub const KABI_DISPLAY_PANEL_UNKNOWN: kabi_display_panel_tech = 0;
pub const KABI_DISPLAY_PANEL_LCD: kabi_display_panel_tech = 1;
pub const KABI_DISPLAY_PANEL_OLED: kabi_display_panel_tech = 2;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_win_surface {
    pub memory: i32,
    pub width: u32,
    pub height: u32,
    pub pitch: u32,
    pub offset: u64,
}
impl Default for kabi_win_surface {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_win_surface>() == 24 && ::core::mem::align_of::<kabi_win_surface>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_win_info {
    pub width: u32,
    pub height: u32,
    pub flags: u32,
    pub surfaces: u32,
    pub format: u32,
    pub transfer: u32,
    pub primaries: u32,
    pub adapter: u32,
}
impl Default for kabi_win_info {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_win_info>() == 32 && ::core::mem::align_of::<kabi_win_info>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_win_pointer {
    pub shape: u32,
    pub width: u32,
    pub height: u32,
    pub hot_x: u32,
    pub hot_y: u32,
    pub reserved: u32,
    pub pixels: *const u32,
}
impl Default for kabi_win_pointer {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_win_pointer>() == 32 && ::core::mem::align_of::<kabi_win_pointer>() == 8);
pub type kabi_window_layer = crate::c_uint;
pub const KABI_LAYER_NORMAL: kabi_window_layer = 0;
pub const KABI_LAYER_DESKTOP: kabi_window_layer = 1;
pub const KABI_LAYER_PANEL: kabi_window_layer = 2;
pub const KABI_LAYER_OVERLAY: kabi_window_layer = 3;
pub type kabi_screen_edge = crate::c_uint;
pub const KABI_EDGE_NONE: kabi_screen_edge = 0;
pub const KABI_EDGE_TOP: kabi_screen_edge = 1;
pub const KABI_EDGE_BOTTOM: kabi_screen_edge = 2;
pub const KABI_EDGE_LEFT: kabi_screen_edge = 3;
pub const KABI_EDGE_RIGHT: kabi_screen_edge = 4;
pub type kabi_shell_window_op = crate::c_uint;
pub const KABI_SHELL_RAISE: kabi_shell_window_op = 0;
pub const KABI_SHELL_MINIMIZE: kabi_shell_window_op = 1;
pub const KABI_SHELL_CLOSE: kabi_shell_window_op = 2;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_display_timing {
    pub pixel_khz: u32,
    pub h_active: u16,
    pub h_front: u16,
    pub h_sync: u16,
    pub h_back: u16,
    pub v_active: u16,
    pub v_front: u16,
    pub v_sync: u16,
    pub v_back: u16,
    pub flags: u32,
}
impl Default for kabi_display_timing {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_display_timing>() == 24 && ::core::mem::align_of::<kabi_display_timing>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_display_plane_info {
    pub kind: u32,
    pub formats: u32,
    pub max_width: u32,
    pub max_height: u32,
    pub flags: u32,
    pub import_formats: u32,
    pub gpu_formats: u32,
}
impl Default for kabi_display_plane_info {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_display_plane_info>() == 28 && ::core::mem::align_of::<kabi_display_plane_info>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_display_head_info {
    pub plane_count: u32,
    pub max_bpc: u32,
    pub flags: u32,
    pub reserved: u32,
    pub max_pixel_khz: u64,
    pub planes: *const kabi_display_plane_info,
}
impl Default for kabi_display_head_info {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_display_head_info>() == 32 && ::core::mem::align_of::<kabi_display_head_info>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_display_connector_info {
    pub kind: u32,
    pub flags: u32,
    pub heads: u32,
    pub label: [crate::c_char; 16],
}
impl Default for kabi_display_connector_info {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_display_connector_info>() == 28 && ::core::mem::align_of::<kabi_display_connector_info>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_display_driver_info {
    pub bytes: u32,
    pub head_count: u32,
    pub connector_count: u32,
    pub reserved: u32,
    pub heads: *const kabi_display_head_info,
    pub connectors: *const kabi_display_connector_info,
}
impl Default for kabi_display_driver_info {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_display_driver_info>() == 32 && ::core::mem::align_of::<kabi_display_driver_info>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_display_link {
    pub bytes: u32,
    pub flags: u32,
    pub payload_kbps: u64,
    pub max_bpc: u32,
    pub timing_count: u32,
    pub timings: *const kabi_display_timing,
    pub dsc_min_bpp_x16: u32,
    pub dsc_max_bpp_x16: u32,
    pub dsc_bpp_inc_x16: u32,
    pub dsc_formats: u32,
    pub dsc_slice_mask: u32,
    pub dsc_max_slice_width: u32,
    pub dsc_version_minor: u16,
    pub dsc_linebuf_depth: u16,
    pub reserved: u32,
}
impl Default for kabi_display_link {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_display_link>() == 64 && ::core::mem::align_of::<kabi_display_link>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_display_branch {
    pub bytes: u32,
    pub parent: u32,
    pub info: kabi_display_connector_info,
    pub path: [crate::c_char; 64],
}
impl Default for kabi_display_branch {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_display_branch>() == 100 && ::core::mem::align_of::<kabi_display_branch>() == 4);
pub type kabi_display_request_kind = crate::c_uint;
pub const KABI_DISPLAY_REQUEST_COMMIT: kabi_display_request_kind = 1;
pub const KABI_DISPLAY_REQUEST_BUFFER_CREATE: kabi_display_request_kind = 2;
pub const KABI_DISPLAY_REQUEST_BUFFER_DESTROY: kabi_display_request_kind = 3;
pub const KABI_DISPLAY_REQUEST_BUFFER_IMPORT: kabi_display_request_kind = 4;
pub const KABI_DISPLAY_REQUEST_BACKLIGHT: kabi_display_request_kind = 5;
pub const KABI_DISPLAY_REQUEST_BUFFER_GPU: kabi_display_request_kind = 6;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_display_commit {
    pub flags: u32,
    pub head: u32,
    pub active: u32,
    pub connector: u32,
    pub serial: u64,
    pub not_before_ns: u64,
    pub bpc: u32,
    pub encoding: u32,
    pub dsc_bpp_x16: u32,
    pub transfer: u32,
    pub primaries: u32,
    pub vrr: u32,
    pub range: u32,
    pub range_signaled: u32,
    pub timing: kabi_display_timing,
    pub hdr: kabi_hdr_metadata,
    pub plane_count: u32,
    pub reserved: u32,
}
impl Default for kabi_display_commit {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_display_commit>() == 120 && ::core::mem::align_of::<kabi_display_commit>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_display_buffer {
    pub buffer: u32,
    pub width: u32,
    pub height: u32,
    pub pitch: u32,
    pub format: u32,
    pub flags: u32,
    pub pages: u64,
    pub gpu: i32,
    pub reserved: u32,
}
impl Default for kabi_display_buffer {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_display_buffer>() == 40 && ::core::mem::align_of::<kabi_display_buffer>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_display_backlight {
    pub connector: u32,
    pub permille: u32,
}
impl Default for kabi_display_backlight {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_display_backlight>() == 8 && ::core::mem::align_of::<kabi_display_backlight>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_display_request {
    pub bytes: u32,
    pub kind: u32,
    pub number: u64,
    pub anon1: kabi_display_request_anon1,
}
impl Default for kabi_display_request {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_display_request>() == 136 && ::core::mem::align_of::<kabi_display_request>() == 8);
#[repr(C)]
#[derive(Copy, Clone)]
pub union kabi_display_request_anon1 {
    pub commit: kabi_display_commit,
    pub buffer: kabi_display_buffer,
    pub backlight: kabi_display_backlight,
}
impl Default for kabi_display_request_anon1 {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
impl ::core::fmt::Debug for kabi_display_request_anon1 {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.write_str("kabi_display_request_anon1")
    }
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_display_buffer_place {
    pub surface: i32,
    pub pitch: u32,
    pub offset: u64,
}
impl Default for kabi_display_buffer_place {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_display_buffer_place>() == 16 && ::core::mem::align_of::<kabi_display_buffer_place>() == 8);
pub type kabi_display_event_kind = crate::c_uint;
pub const KABI_DISPLAY_EVENT_DONE: kabi_display_event_kind = 1;
pub const KABI_DISPLAY_EVENT_VBLANK: kabi_display_event_kind = 2;
pub const KABI_DISPLAY_EVENT_LOST: kabi_display_event_kind = 3;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_display_event {
    pub kind: u32,
    pub head: u32,
    pub number: u64,
    pub time_ns: u64,
}
impl Default for kabi_display_event {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_display_event>() == 24 && ::core::mem::align_of::<kabi_display_event>() == 8);
pub type kabi_display_head_event_kind = crate::c_uint;
pub const KABI_DISPLAY_HEAD_EVENT_DONE: kabi_display_head_event_kind = 1;
pub const KABI_DISPLAY_HEAD_EVENT_VBLANK: kabi_display_head_event_kind = 2;
pub const KABI_DISPLAY_HEAD_EVENT_LOST: kabi_display_head_event_kind = 3;
pub const KABI_DISPLAY_HEAD_EVENT_MODE_CHANGED: kabi_display_head_event_kind = 4;
pub type kabi_display_buffer_source = crate::c_uint;
pub const KABI_DISPLAY_BUF_SRC_SHARED: kabi_display_buffer_source = 1;
pub const KABI_DISPLAY_BUF_SRC_GPU: kabi_display_buffer_source = 2;
pub const KABI_DISPLAY_BUF_SRC_DRIVER: kabi_display_buffer_source = 3;
pub type kabi_gpu_priority = crate::c_uint;
pub const KABI_GPU_PRIORITY_APPLICATION: kabi_gpu_priority = 0;
pub const KABI_GPU_PRIORITY_COMPOSITOR: kabi_gpu_priority = 1;
pub type kabi_net_family = crate::c_uint;
pub const KABI_NET_ANY: kabi_net_family = 0;
pub const KABI_NET_IPV4: kabi_net_family = 4;
pub const KABI_NET_IPV6: kabi_net_family = 6;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_net_ip {
    pub family: u8,
    pub reserved: [u8; 3],
    pub zone: u32,
    pub bytes: [u8; 16],
}
impl Default for kabi_net_ip {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_net_ip>() == 24 && ::core::mem::align_of::<kabi_net_ip>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_net_endpoint {
    pub ip: kabi_net_ip,
    pub port: u16,
    pub reserved: u16,
    pub reserved2: u32,
}
impl Default for kabi_net_endpoint {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_net_endpoint>() == 32 && ::core::mem::align_of::<kabi_net_endpoint>() == 4);
pub type kabi_net_origin = crate::c_uint;
pub const KABI_NET_ORIGIN_LINK: kabi_net_origin = 0;
pub const KABI_NET_ORIGIN_MANUAL: kabi_net_origin = 1;
pub const KABI_NET_ORIGIN_DHCP: kabi_net_origin = 2;
pub const KABI_NET_ORIGIN_SLAAC: kabi_net_origin = 3;
pub const KABI_NET_ORIGIN_TEMPORARY: kabi_net_origin = 4;
pub const KABI_NET_ORIGIN_RA: kabi_net_origin = 5;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_net_adapter {
    pub id: u32,
    pub flags: u32,
    pub mac: [u8; 6],
    pub reserved: u16,
    pub mtu: u32,
    pub mtu_max: u32,
    pub speed: u64,
    pub tx_queues: u32,
    pub rx_queues: u32,
    pub name: [crate::c_char; 32],
    pub location: [crate::c_char; 48],
}
impl Default for kabi_net_adapter {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_net_adapter>() == 120 && ::core::mem::align_of::<kabi_net_adapter>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_net_stats {
    pub rx_frames: u64,
    pub rx_bytes: u64,
    pub rx_multicast: u64,
    pub rx_dropped: u64,
    pub rx_errors: u64,
    pub tx_frames: u64,
    pub tx_bytes: u64,
    pub tx_dropped: u64,
    pub tx_errors: u64,
}
impl Default for kabi_net_stats {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_net_stats>() == 72 && ::core::mem::align_of::<kabi_net_stats>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_net_adapter_config {
    pub mtu: u32,
    pub flags: u32,
}
impl Default for kabi_net_adapter_config {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_net_adapter_config>() == 8 && ::core::mem::align_of::<kabi_net_adapter_config>() == 4);
pub type kabi_net_address_state = crate::c_uint;
pub const KABI_NET_TENTATIVE: kabi_net_address_state = 0;
pub const KABI_NET_PREFERRED: kabi_net_address_state = 1;
pub const KABI_NET_DEPRECATED: kabi_net_address_state = 2;
pub const KABI_NET_DUPLICATE: kabi_net_address_state = 3;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_net_address {
    pub adapter: u32,
    pub prefix: u8,
    pub state: u8,
    pub origin: u8,
    pub reserved: u8,
    pub ip: kabi_net_ip,
    pub preferred_until: u64,
    pub valid_until: u64,
}
impl Default for kabi_net_address {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_net_address>() == 48 && ::core::mem::align_of::<kabi_net_address>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_net_route {
    pub destination: kabi_net_ip,
    pub gateway: kabi_net_ip,
    pub adapter: u32,
    pub metric: u32,
    pub prefix: u8,
    pub origin: u8,
    pub reserved: [u8; 2],
    pub mtu: u32,
    pub valid_until: u64,
}
impl Default for kabi_net_route {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_net_route>() == 72 && ::core::mem::align_of::<kabi_net_route>() == 8);
pub type kabi_net_neighbor_state = crate::c_uint;
pub const KABI_NET_NEIGHBOR_INCOMPLETE: kabi_net_neighbor_state = 0;
pub const KABI_NET_NEIGHBOR_REACHABLE: kabi_net_neighbor_state = 1;
pub const KABI_NET_NEIGHBOR_STALE: kabi_net_neighbor_state = 2;
pub const KABI_NET_NEIGHBOR_DELAY: kabi_net_neighbor_state = 3;
pub const KABI_NET_NEIGHBOR_PROBE: kabi_net_neighbor_state = 4;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_net_neighbor {
    pub adapter: u32,
    pub state: u8,
    pub router: u8,
    pub mac: [u8; 6],
    pub ip: kabi_net_ip,
}
impl Default for kabi_net_neighbor {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_net_neighbor>() == 36 && ::core::mem::align_of::<kabi_net_neighbor>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_net_dns {
    pub adapter: u32,
    pub origin: u8,
    pub reserved: [u8; 3],
    pub ip: kabi_net_ip,
    pub valid_until: u64,
}
impl Default for kabi_net_dns {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_net_dns>() == 40 && ::core::mem::align_of::<kabi_net_dns>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_net_received {
    pub from: kabi_net_endpoint,
    pub to: kabi_net_ip,
    pub adapter: u32,
    pub result: i32,
    pub data: *mut crate::c_void,
    pub capacity: u64,
    pub bytes: u64,
    pub mtu: u32,
    pub reserved: u32,
}
impl Default for kabi_net_received {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_net_received>() == 96 && ::core::mem::align_of::<kabi_net_received>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_net_echo {
    pub peer: kabi_net_ip,
    pub sequence: u16,
    pub hop_limit: u8,
    pub reserved: u8,
    pub reserved2: u32,
    pub data: *mut crate::c_void,
    pub capacity: u64,
    pub bytes: u64,
}
impl Default for kabi_net_echo {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_net_echo>() == 56 && ::core::mem::align_of::<kabi_net_echo>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_net_l2_frame {
    pub peer: [u8; 6],
    pub to: [u8; 6],
    pub reserved: u32,
    pub data: *mut crate::c_void,
    pub capacity: u64,
    pub bytes: u64,
}
impl Default for kabi_net_l2_frame {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_net_l2_frame>() == 40 && ::core::mem::align_of::<kabi_net_l2_frame>() == 8);
pub type kabi_net_tcp_state = crate::c_uint;
pub const KABI_TCP_LISTEN: kabi_net_tcp_state = 0;
pub const KABI_TCP_SYN_SENT: kabi_net_tcp_state = 1;
pub const KABI_TCP_SYN_RECEIVED: kabi_net_tcp_state = 2;
pub const KABI_TCP_ESTABLISHED: kabi_net_tcp_state = 3;
pub const KABI_TCP_FIN_WAIT_1: kabi_net_tcp_state = 4;
pub const KABI_TCP_FIN_WAIT_2: kabi_net_tcp_state = 5;
pub const KABI_TCP_CLOSE_WAIT: kabi_net_tcp_state = 6;
pub const KABI_TCP_CLOSING: kabi_net_tcp_state = 7;
pub const KABI_TCP_LAST_ACK: kabi_net_tcp_state = 8;
pub const KABI_TCP_TIME_WAIT: kabi_net_tcp_state = 9;
pub const KABI_TCP_CLOSED: kabi_net_tcp_state = 10;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_net_tcp_status {
    pub state: u32,
    pub result: i32,
    pub mss: u32,
    pub cwnd: u32,
    pub send_window: u32,
    pub stalled: u32,
    pub srtt_ns: u64,
    pub rttvar_ns: u64,
    pub unsent: u64,
    pub in_flight: u64,
    pub readable: u64,
    pub retransmits: u64,
}
impl Default for kabi_net_tcp_status {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_net_tcp_status>() == 72 && ::core::mem::align_of::<kabi_net_tcp_status>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_net_tcp_options {
    pub keepalive_idle: u64,
    pub keepalive_interval: u64,
    pub give_up: u64,
    pub keepalive_probes: u32,
    pub keepalive_on: u32,
    pub no_delay: u32,
    pub reserved: u32,
    pub send_bytes: u64,
    pub receive_bytes: u64,
}
impl Default for kabi_net_tcp_options {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_net_tcp_options>() == 56 && ::core::mem::align_of::<kabi_net_tcp_options>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_net_driver_info {
    pub bytes: u32,
    pub mac: [u8; 6],
    pub reserved: u16,
    pub kind: [crate::c_char; 16],
    pub tx_queues: u32,
    pub rx_queues: u32,
    pub slots: u32,
    pub slot_bytes: u32,
    pub mtu_max: u32,
    pub offloads: u32,
    pub tso_max_bytes: u32,
    pub tso_max_segments: u32,
    pub multicast_max: u32,
    pub reserved2: u32,
}
impl Default for kabi_net_driver_info {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_net_driver_info>() == 68 && ::core::mem::align_of::<kabi_net_driver_info>() == 4);
pub type kabi_audio_kind = crate::c_uint;
pub const KABI_AUDIO_KIND_SPEAKER: kabi_audio_kind = 0;
pub const KABI_AUDIO_KIND_HEADPHONE: kabi_audio_kind = 1;
pub const KABI_AUDIO_KIND_LINE: kabi_audio_kind = 2;
pub const KABI_AUDIO_KIND_DISPLAY: kabi_audio_kind = 3;
pub const KABI_AUDIO_KIND_DIGITAL: kabi_audio_kind = 4;
pub const KABI_AUDIO_KIND_REMOTE: kabi_audio_kind = 5;
pub const KABI_AUDIO_KIND_OTHER: kabi_audio_kind = 6;
pub const KABI_AUDIO_KIND_MICROPHONE: kabi_audio_kind = 7;
pub type kabi_audio_jack = crate::c_uint;
pub const KABI_AUDIO_JACK_NONE: kabi_audio_jack = 0;
pub const KABI_AUDIO_JACK_EMPTY: kabi_audio_jack = 1;
pub const KABI_AUDIO_JACK_PLUGGED: kabi_audio_jack = 2;
pub type kabi_audio_connectivity = crate::c_uint;
pub const KABI_AUDIO_JACK: kabi_audio_connectivity = 0;
pub const KABI_AUDIO_FIXED: kabi_audio_connectivity = 1;
pub const KABI_AUDIO_JACK_AND_FIXED: kabi_audio_connectivity = 2;
pub type kabi_audio_color = crate::c_uint;
pub const KABI_AUDIO_COLOR_UNKNOWN: kabi_audio_color = 0;
pub const KABI_AUDIO_COLOR_BLACK: kabi_audio_color = 1;
pub const KABI_AUDIO_COLOR_GREY: kabi_audio_color = 2;
pub const KABI_AUDIO_COLOR_BLUE: kabi_audio_color = 3;
pub const KABI_AUDIO_COLOR_GREEN: kabi_audio_color = 4;
pub const KABI_AUDIO_COLOR_RED: kabi_audio_color = 5;
pub const KABI_AUDIO_COLOR_ORANGE: kabi_audio_color = 6;
pub const KABI_AUDIO_COLOR_YELLOW: kabi_audio_color = 7;
pub const KABI_AUDIO_COLOR_PURPLE: kabi_audio_color = 8;
pub const KABI_AUDIO_COLOR_PINK: kabi_audio_color = 9;
pub const KABI_AUDIO_COLOR_WHITE: kabi_audio_color = 10;
pub const KABI_AUDIO_COLOR_OTHER: kabi_audio_color = 11;
pub type kabi_audio_place = crate::c_uint;
pub const KABI_AUDIO_PLACE_UNKNOWN: kabi_audio_place = 0;
pub const KABI_AUDIO_PLACE_REAR: kabi_audio_place = 1;
pub const KABI_AUDIO_PLACE_FRONT: kabi_audio_place = 2;
pub const KABI_AUDIO_PLACE_LEFT: kabi_audio_place = 3;
pub const KABI_AUDIO_PLACE_RIGHT: kabi_audio_place = 4;
pub const KABI_AUDIO_PLACE_TOP: kabi_audio_place = 5;
pub const KABI_AUDIO_PLACE_BOTTOM: kabi_audio_place = 6;
pub const KABI_AUDIO_PLACE_DRIVE_BAY: kabi_audio_place = 7;
pub const KABI_AUDIO_PLACE_INSIDE: kabi_audio_place = 8;
pub const KABI_AUDIO_PLACE_DOCK: kabi_audio_place = 9;
pub const KABI_AUDIO_PLACE_LID: kabi_audio_place = 10;
pub type kabi_audio_connector = crate::c_uint;
pub const KABI_AUDIO_CONNECTOR_UNKNOWN: kabi_audio_connector = 0;
pub const KABI_AUDIO_CONNECTOR_RCA: kabi_audio_connector = 1;
pub const KABI_AUDIO_CONNECTOR_OPTICAL: kabi_audio_connector = 2;
pub const KABI_AUDIO_CONNECTOR_HDMI: kabi_audio_connector = 3;
pub const KABI_AUDIO_CONNECTOR_DISPLAYPORT: kabi_audio_connector = 4;
pub type kabi_audio_direction = crate::c_uint;
pub const KABI_AUDIO_DIRECTION_OUTPUT: kabi_audio_direction = 0;
pub const KABI_AUDIO_DIRECTION_INPUT: kabi_audio_direction = 1;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_audio_size {
    pub bits: u8,
    pub container: u8,
}
impl Default for kabi_audio_size {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_audio_size>() == 2 && ::core::mem::align_of::<kabi_audio_size>() == 1);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_audio_device_format {
    pub rate: u32,
    pub channels: u16,
    pub bits: u8,
    pub container: u8,
}
impl Default for kabi_audio_device_format {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_audio_device_format>() == 8 && ::core::mem::align_of::<kabi_audio_device_format>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_audio_device_ring {
    pub memory: i32,
    pub block_frames: u32,
    pub blocks: u32,
}
impl Default for kabi_audio_device_ring {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_audio_device_ring>() == 12 && ::core::mem::align_of::<kabi_audio_device_ring>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_audio_device_status {
    pub position: u64,
    pub at_ns: u64,
    pub generation: u32,
    pub guard_frames: u32,
    pub running: u32,
    pub errors: u32,
}
impl Default for kabi_audio_device_status {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_audio_device_status>() == 32 && ::core::mem::align_of::<kabi_audio_device_status>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_audio_port_spec {
    pub bytes: u32,
    pub direction: u32,
    pub kind: u32,
    pub place: u32,
    pub jack: u32,
    pub connector: u32,
    pub connectivity: u32,
    pub flags: u32,
    pub rate_count: u32,
    pub size_count: u32,
    pub channels_low: u32,
    pub channels_high: u32,
    pub block_align: u32,
    pub blocks_low: u32,
    pub blocks_high: u32,
    pub key_bytes: u32,
    pub block_bytes_high: u64,
    pub ring_bytes_high: u64,
    pub rates: *const u32,
    pub sizes: *const kabi_audio_size,
    pub key: *const crate::c_char,
    pub peer: *const crate::c_char,
    pub peer_bytes: u32,
    pub color: u32,
}
impl Default for kabi_audio_port_spec {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_audio_port_spec>() == 120 && ::core::mem::align_of::<kabi_audio_port_spec>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_audio_port_want {
    pub stream: u64,
    pub device: u64,
    pub format: kabi_audio_device_format,
    pub ring: i32,
    pub run: u32,
    pub ring_bytes: u64,
    pub block_frames: u32,
    pub blocks: u32,
    pub frame_bytes: u32,
    pub starts: u32,
}
impl Default for kabi_audio_port_want {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_audio_port_want>() == 56 && ::core::mem::align_of::<kabi_audio_port_want>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_audio_port_position {
    pub stream: u64,
    pub frames: u64,
    pub at_ns: u64,
    pub starts: u32,
    pub generation: u32,
    pub guard_frames: u32,
    pub running: u32,
    pub errors: u32,
    pub reserved: u32,
}
impl Default for kabi_audio_port_position {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_audio_port_position>() == 48 && ::core::mem::align_of::<kabi_audio_port_position>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_audio_port_state {
    pub bytes: u32,
    pub available: u32,
    pub jack: u32,
    pub connector: u32,
    pub peer: *const crate::c_char,
    pub peer_bytes: u32,
    pub rate_count: u32,
    pub rates: *const u32,
    pub sizes: *const kabi_audio_size,
    pub size_count: u32,
    pub channels_low: u32,
    pub channels_high: u32,
    pub reserved: u32,
}
impl Default for kabi_audio_port_state {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_audio_port_state>() == 64 && ::core::mem::align_of::<kabi_audio_port_state>() == 8);
pub type kabi_audio_sample = crate::c_uint;
pub const KABI_AUDIO_S16: kabi_audio_sample = 0;
pub const KABI_AUDIO_S32: kabi_audio_sample = 1;
pub const KABI_AUDIO_F32: kabi_audio_sample = 2;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_audio_format {
    pub rate: u32,
    pub channels: u16,
    pub sample: u16,
}
impl Default for kabi_audio_format {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_audio_format>() == 8 && ::core::mem::align_of::<kabi_audio_format>() == 4);
pub type kabi_audio_op = crate::c_uint;
pub const KABI_AUDIO_OP_OPEN: kabi_audio_op = 1;
pub const KABI_AUDIO_OP_FLUSH: kabi_audio_op = 2;
pub const KABI_AUDIO_OP_KICK: kabi_audio_op = 3;
pub const KABI_AUDIO_OP_OUTPUTS: kabi_audio_op = 4;
pub const KABI_AUDIO_OP_WATCH: kabi_audio_op = 5;
pub const KABI_AUDIO_OP_INPUTS: kabi_audio_op = 6;
pub const KABI_AUDIO_OP_CAPTURE_OPEN: kabi_audio_op = 7;
pub const KABI_AUDIO_OP_CAPTURE_START: kabi_audio_op = 8;
pub const KABI_AUDIO_OP_CAPTURE_STOP: kabi_audio_op = 9;
pub const KABI_AUDIO_OP_PERMITS: kabi_audio_op = 10;
pub const KABI_AUDIO_OP_PERMIT: kabi_audio_op = 11;
pub type kabi_audio_permit_state = crate::c_uint;
pub const KABI_AUDIO_PERMIT_ASKED: kabi_audio_permit_state = 0;
pub const KABI_AUDIO_PERMIT_ALLOWED: kabi_audio_permit_state = 1;
pub const KABI_AUDIO_PERMIT_REFUSED: kabi_audio_permit_state = 2;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_audio_permit {
    pub user: u32,
    pub state: u32,
    pub program: u64,
}
impl Default for kabi_audio_permit {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_audio_permit>() == 16 && ::core::mem::align_of::<kabi_audio_permit>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_audio_capture_status {
    pub available_frames: u32,
    pub generation: u32,
    pub captured_frames: u64,
    pub read_frames: u64,
    pub captured_at_ns: u64,
    pub overruns: u64,
    pub flags: u32,
    pub running: u32,
    pub revoked: u32,
    pub reserved: u32,
}
impl Default for kabi_audio_capture_status {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_audio_capture_status>() == 56 && ::core::mem::align_of::<kabi_audio_capture_status>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_audio_status {
    pub queued_frames: u32,
    pub device_pending_frames: u32,
    pub played_frames: u64,
    pub committed_frames: u64,
    pub generation: u32,
    pub flags: u32,
    pub underruns: u64,
    pub underrun_ns: u64,
    pub played_at_ns: u64,
    pub pace_ppb: i64,
}
impl Default for kabi_audio_status {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_audio_status>() == 64 && ::core::mem::align_of::<kabi_audio_status>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_audio_output {
    pub bytes: u32,
    pub playing: u32,
    pub format: kabi_audio_device_format,
}
impl Default for kabi_audio_output {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_audio_output>() == 16 && ::core::mem::align_of::<kabi_audio_output>() == 4);
pub type kabi_setting_domain = crate::c_uint;
pub const KABI_DOMAIN_BOOT: kabi_setting_domain = 0;
pub const KABI_DOMAIN_AUDIO: kabi_setting_domain = 1;
pub const KABI_DOMAIN_DISPLAY: kabi_setting_domain = 2;
pub const KABI_DOMAIN_WINDOW: kabi_setting_domain = 3;
pub const KABI_DOMAIN_INPUT: kabi_setting_domain = 4;
pub const KABI_DOMAIN_POWER: kabi_setting_domain = 5;
pub const KABI_DOMAIN_NETWORK: kabi_setting_domain = 6;
pub const KABI_DOMAIN_TIME: kabi_setting_domain = 7;
pub const KABI_DOMAIN_LANGUAGE: kabi_setting_domain = 8;
pub const KABI_DOMAIN_PACKAGES: kabi_setting_domain = 9;
pub const KABI_DOMAIN_COUNT: kabi_setting_domain = 10;
pub type kabi_audio_key = crate::c_uint;
pub const KABI_AUDIO_VOLUME: kabi_audio_key = 0;
pub const KABI_AUDIO_MUTED: kabi_audio_key = 1;
pub const KABI_AUDIO_OUTPUT: kabi_audio_key = 2;
pub const KABI_AUDIO_FORMAT_RATE: kabi_audio_key = 3;
pub const KABI_AUDIO_FORMAT_BITS: kabi_audio_key = 4;
pub const KABI_AUDIO_FORMAT_CHANNELS: kabi_audio_key = 5;
pub const KABI_AUDIO_INPUT: kabi_audio_key = 6;
pub const KABI_AUDIO_PERMITS: kabi_audio_key = 7;
pub const KABI_AUDIO_KEY_COUNT: kabi_audio_key = 8;
pub type kabi_display_key = crate::c_uint;
pub const KABI_DISPLAY_KEY_COUNT: kabi_display_key = 0;
pub type kabi_window_key = crate::c_uint;
pub const KABI_WINDOW_KEY_COUNT: kabi_window_key = 0;
pub type kabi_input_key = crate::c_uint;
pub const KABI_INPUT_POINTER_SPEED: kabi_input_key = 0;
pub const KABI_INPUT_POINTER_ACCEL: kabi_input_key = 1;
pub const KABI_INPUT_SCROLL_NATURAL: kabi_input_key = 2;
pub const KABI_INPUT_DOUBLE_CLICK_MS: kabi_input_key = 3;
pub const KABI_INPUT_REPEAT_DELAY_MS: kabi_input_key = 4;
pub const KABI_INPUT_REPEAT_INTERVAL_MS: kabi_input_key = 5;
pub const KABI_INPUT_LAYOUT: kabi_input_key = 6;
pub const KABI_INPUT_DEVICE: kabi_input_key = 7;
pub const KABI_INPUT_WAKE: kabi_input_key = 8;
pub const KABI_INPUT_TOUCHPAD_TAP: kabi_input_key = 9;
pub const KABI_INPUT_TOUCHPAD_NATURAL: kabi_input_key = 10;
pub const KABI_INPUT_TOUCHPAD_SPEED: kabi_input_key = 11;
pub const KABI_INPUT_KEY_COUNT: kabi_input_key = 12;
pub type kabi_power_key = crate::c_uint;
pub const KABI_POWER_COOLING_MODE: kabi_power_key = 0;
pub const KABI_POWER_COOLING_ACOUSTIC: kabi_power_key = 1;
pub const KABI_POWER_COOLING_POWER: kabi_power_key = 2;
pub const KABI_POWER_KEY_COUNT: kabi_power_key = 3;
pub type kabi_cooling_mode = crate::c_uint;
pub const KABI_COOLING_ACTIVE: kabi_cooling_mode = 0;
pub const KABI_COOLING_PASSIVE: kabi_cooling_mode = 1;
pub const KABI_COOLING_MODE_COUNT: kabi_cooling_mode = 2;
pub type kabi_network_key = crate::c_uint;
pub const KABI_NETWORK_KEY_COUNT: kabi_network_key = 0;
pub type kabi_time_key = crate::c_uint;
pub const KABI_TIME_KEY_COUNT: kabi_time_key = 0;
pub type kabi_setting_type = crate::c_uint;
pub const KABI_SETTING_BOOL: kabi_setting_type = 0;
pub const KABI_SETTING_INT: kabi_setting_type = 1;
pub const KABI_SETTING_ENDPOINT: kabi_setting_type = 2;
pub const KABI_SETTING_MONITOR_MODE: kabi_setting_type = 3;
pub const KABI_SETTING_MONITOR_PLACE: kabi_setting_type = 4;
pub const KABI_SETTING_DEVICE: kabi_setting_type = 5;
pub const KABI_SETTING_INPUT_DEVICE: kabi_setting_type = 6;
pub type kabi_setting_unit = crate::c_uint;
pub const KABI_UNIT_LEVEL: kabi_setting_unit = 0;
pub const KABI_UNIT_MILLISECONDS: kabi_setting_unit = 1;
pub const KABI_UNIT_MINUTES: kabi_setting_unit = 2;
pub const KABI_UNIT_PERCENT: kabi_setting_unit = 3;
pub const KABI_UNIT_PORT: kabi_setting_unit = 4;
pub const KABI_UNIT_ITEMS: kabi_setting_unit = 5;
pub type kabi_setting_scope = crate::c_uint;
pub const KABI_SCOPE_MACHINE: kabi_setting_scope = 0;
pub const KABI_SCOPE_USER: kabi_setting_scope = 1;
pub const KABI_SCOPE_DEVICE: kabi_setting_scope = 2;
pub const KABI_SCOPE_PROGRAM: kabi_setting_scope = 3;
pub const KABI_SCOPE_USER_DEVICE: kabi_setting_scope = 4;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_setting_desc {
    pub domain: u32,
    pub key: u32,
    pub type_: u32,
    pub size: u32,
    pub flags: u32,
    pub scope: u32,
    pub low: i64,
    pub high: i64,
    pub fallback: i64,
    pub name: [crate::c_char; 48],
    pub unit: u32,
    pub step: i32,
    pub choice_count: u32,
    pub choices: [i32; 16],
}
impl Default for kabi_setting_desc {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_setting_desc>() == 176 && ::core::mem::align_of::<kabi_setting_desc>() == 8);
pub type kabi_private_region = crate::c_uint;
pub const KABI_REGION_SETTINGS: kabi_private_region = 1;
pub const KABI_REGION_USERS: kabi_private_region = 2;
pub const KABI_REGION_SECRETS: kabi_private_region = 3;
pub const KABI_REGION_PROGRAMS: kabi_private_region = 4;
pub const KABI_REGION_NETWORK: kabi_private_region = 5;
pub const KABI_REGION_TIME: kabi_private_region = 6;
pub const KABI_REGION_FIRST_FREE: kabi_private_region = 16;
pub type kabi_time_setting_key = crate::c_uint;
pub const KABI_TIME_ZONE: kabi_time_setting_key = 0;
pub const KABI_TIME_SYNC: kabi_time_setting_key = 1;
pub const KABI_TIME_SERVER: kabi_time_setting_key = 2;
pub type kabi_network_setting_key = crate::c_uint;
pub const KABI_NETWORK_DNS_SERVER: kabi_network_setting_key = 0;
pub const KABI_NETWORK_FIXED_IPV4: kabi_network_setting_key = 1;
pub const KABI_NETWORK_FIXED_IPV6: kabi_network_setting_key = 2;
pub const KABI_NETWORK_PROXY_HOST: kabi_network_setting_key = 3;
pub const KABI_NETWORK_PROXY_PORT: kabi_network_setting_key = 4;
pub const KABI_NETWORK_MACHINE_NAME: kabi_network_setting_key = 5;
pub type kabi_language_setting_key = crate::c_uint;
pub const KABI_LANGUAGE_UI: kabi_language_setting_key = 0;
pub const KABI_LANGUAGE_REGION: kabi_language_setting_key = 1;
pub const KABI_LANGUAGE_DATE_ORDER: kabi_language_setting_key = 2;
pub const KABI_LANGUAGE_CLOCK: kabi_language_setting_key = 3;
pub const KABI_LANGUAGE_NUMBER: kabi_language_setting_key = 4;
pub const KABI_LANGUAGE_LOGIN: kabi_language_setting_key = 5;
pub type kabi_language = crate::c_uint;
pub const KABI_LANGUAGE_JAPANESE: kabi_language = 0;
pub const KABI_LANGUAGE_ENGLISH: kabi_language = 1;
pub const KABI_LANGUAGE_COUNT: kabi_language = 2;
pub type kabi_region = crate::c_uint;
pub const KABI_REGION_JAPAN: kabi_region = 0;
pub const KABI_REGION_US: kabi_region = 1;
pub const KABI_REGION_UK: kabi_region = 2;
pub const KABI_REGION_COUNT: kabi_region = 3;
pub type kabi_date_order = crate::c_uint;
pub const KABI_DATE_OF_REGION: kabi_date_order = 0;
pub const KABI_DATE_YMD: kabi_date_order = 1;
pub const KABI_DATE_MDY: kabi_date_order = 2;
pub const KABI_DATE_DMY: kabi_date_order = 3;
pub const KABI_DATE_ORDER_COUNT: kabi_date_order = 4;
pub type kabi_clock_style = crate::c_uint;
pub const KABI_CLOCK_OF_REGION: kabi_clock_style = 0;
pub const KABI_CLOCK_24: kabi_clock_style = 1;
pub const KABI_CLOCK_12: kabi_clock_style = 2;
pub const KABI_CLOCK_STYLE_COUNT: kabi_clock_style = 3;
pub type kabi_number_style = crate::c_uint;
pub const KABI_NUMBER_OF_REGION: kabi_number_style = 0;
pub const KABI_NUMBER_COMMA_POINT: kabi_number_style = 1;
pub const KABI_NUMBER_POINT_COMMA: kabi_number_style = 2;
pub const KABI_NUMBER_SPACE_COMMA: kabi_number_style = 3;
pub const KABI_NUMBER_STYLE_COUNT: kabi_number_style = 4;
pub type kabi_packages_setting_key = crate::c_uint;
pub const KABI_PACKAGES_KEEP: kabi_packages_setting_key = 0;
pub type kabi_setting_apply = crate::c_uint;
pub const KABI_APPLY_NOW: kabi_setting_apply = 0;
pub const KABI_APPLY_TRIAL: kabi_setting_apply = 1;
pub const KABI_APPLY_RESTART: kabi_setting_apply = 2;
pub const KABI_APPLY_NONE: kabi_setting_apply = 3;
pub type kabi_setting_form = crate::c_uint;
pub const KABI_FORM_ANY: kabi_setting_form = 0;
pub const KABI_FORM_HOST_LABEL: kabi_setting_form = 1;
pub const KABI_FORM_TIME_ZONE: kabi_setting_form = 2;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_setting_decl {
    pub domain: u32,
    pub key: u32,
    pub type_: u32,
    pub scope: u8,
    pub apply: u8,
    pub flags: u8,
    pub form: u8,
    pub min: i64,
    pub max: i64,
    pub fallback: i64,
    pub fallback_text: [crate::c_char; 128],
    pub name: [crate::c_char; 48],
    pub unit: u32,
    pub step: i32,
    pub choice_count: u32,
    pub choices: [i32; 16],
    pub label: [crate::c_char; 64],
    pub about: [crate::c_char; 160],
    pub options: [crate::c_char; 256],
}
impl Default for kabi_setting_decl {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_setting_decl>() == 776 && ::core::mem::align_of::<kabi_setting_decl>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_setting_id {
    pub domain: u32,
    pub key: u32,
    pub device: u64,
    pub program: u64,
    pub user: u32,
    pub reserved: u32,
}
impl Default for kabi_setting_id {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_setting_id>() == 32 && ::core::mem::align_of::<kabi_setting_id>() == 8);
pub type kabi_settings_op = crate::c_uint;
pub const KABI_SETTINGS_GET: kabi_settings_op = 1;
pub const KABI_SETTINGS_SET: kabi_settings_op = 2;
pub const KABI_SETTINGS_TRY: kabi_settings_op = 3;
pub const KABI_SETTINGS_COMMIT: kabi_settings_op = 4;
pub const KABI_SETTINGS_REVERT: kabi_settings_op = 5;
pub const KABI_SETTINGS_WATCH: kabi_settings_op = 6;
pub const KABI_SETTINGS_LIST: kabi_settings_op = 7;
pub const KABI_SETTINGS_DECLARE: kabi_settings_op = 8;
pub const KABI_SETTINGS_APPLY: kabi_settings_op = 9;
pub const KABI_SETTINGS_SESSION: kabi_settings_op = 10;
pub const KABI_SETTINGS_PREVIEW: kabi_settings_op = 11;
pub type kabi_setting_reason = crate::c_uint;
pub const KABI_SETTING_OK: kabi_setting_reason = 0;
pub const KABI_SETTING_UNKNOWN_KEY: kabi_setting_reason = 1;
pub const KABI_SETTING_WRONG_TYPE: kabi_setting_reason = 2;
pub const KABI_SETTING_OUT_OF_RANGE: kabi_setting_reason = 3;
pub const KABI_SETTING_NOT_ALLOWED: kabi_setting_reason = 4;
pub const KABI_SETTING_APPLY_REFUSED: kabi_setting_reason = 5;
pub const KABI_SETTING_APPLY_GONE: kabi_setting_reason = 6;
pub const KABI_SETTING_SAVE_FAILED: kabi_setting_reason = 7;
pub const KABI_SETTING_NO_TRIAL: kabi_setting_reason = 8;
pub const KABI_SETTING_NEEDS_TRIAL: kabi_setting_reason = 9;
pub const KABI_SETTING_BUSY: kabi_setting_reason = 10;
pub const KABI_SETTING_BAD_DECLARATION: kabi_setting_reason = 11;
pub const KABI_SETTING_NOT_THE_SAME: kabi_setting_reason = 12;
pub const KABI_SETTING_BAD_FORM: kabi_setting_reason = 13;
pub const KABI_SETTING_UNSUPPORTED: kabi_setting_reason = 14;
pub type kabi_setting_change = crate::c_uint;
pub const KABI_SETTING_CHANGED: kabi_setting_change = 0;
pub const KABI_SETTING_ON_TRIAL: kabi_setting_change = 1;
pub const KABI_SETTING_REVERTED: kabi_setting_change = 2;
pub const KABI_SETTING_REDECLARED: kabi_setting_change = 3;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_settings_changed {
    pub id: kabi_setting_id,
    pub what: u32,
    pub remaining_ms: u32,
}
impl Default for kabi_settings_changed {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_settings_changed>() == 40 && ::core::mem::align_of::<kabi_settings_changed>() == 8);
pub type kabi_display_service_key = crate::c_uint;
pub const KABI_DISPLAY_MODE: kabi_display_service_key = 0;
pub const KABI_DISPLAY_PLACE: kabi_display_service_key = 1;
pub const KABI_DISPLAY_SCALE: kabi_display_service_key = 2;
pub const KABI_DISPLAY_PRIMARY: kabi_display_service_key = 3;
pub const KABI_DISPLAY_BRIGHTNESS: kabi_display_service_key = 4;
pub type kabi_power_service_key = crate::c_uint;
pub const KABI_POWER_BUTTON: kabi_power_service_key = 3;
pub const KABI_POWER_LID: kabi_power_service_key = 4;
pub const KABI_POWER_IDLE_MINUTES: kabi_power_service_key = 5;
pub const KABI_POWER_IDLE_ANSWER: kabi_power_service_key = 6;
pub const KABI_POWER_ALLOW_SLEEP: kabi_power_service_key = 7;
pub const KABI_POWER_ALLOW_HIBERNATE: kabi_power_service_key = 8;
pub const KABI_POWER_SLEEP_BUTTON: kabi_power_service_key = 9;
pub type kabi_power_answer = crate::c_uint;
pub const KABI_POWER_ANSWER_NOTHING: kabi_power_answer = 0;
pub const KABI_POWER_ANSWER_SLEEP: kabi_power_answer = 1;
pub const KABI_POWER_ANSWER_HIBERNATE: kabi_power_answer = 2;
pub const KABI_POWER_ANSWER_OFF: kabi_power_answer = 3;
pub type kabi_textinput_service_key = crate::c_uint;
pub const KABI_INPUT_METHOD: kabi_textinput_service_key = 12;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct nos_file {
    pub magic: [u8; 8],
    pub format: u32,
    pub kind: u32,
    pub head_bytes: u32,
    pub slice_count: u32,
    pub slice_bytes: u32,
    pub table_count: u32,
    pub table_bytes: u32,
    pub reserved: u32,
    pub slices: u64,
    pub tables: u64,
}
impl Default for nos_file {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<nos_file>() == 56 && ::core::mem::align_of::<nos_file>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct nos_table {
    pub type_: u32,
    pub flags: u32,
    pub entry_bytes: u32,
    pub reserved: u32,
    pub offset: u64,
    pub bytes: u64,
}
impl Default for nos_table {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<nos_table>() == 32 && ::core::mem::align_of::<nos_table>() == 8);
pub type kabi_hal_resource_kind = crate::c_uint;
pub const KABI_HAL_MEMORY: kabi_hal_resource_kind = 0;
pub const KABI_HAL_PORT: kabi_hal_resource_kind = 1;
pub const KABI_HAL_GSI: kabi_hal_resource_kind = 2;
pub const KABI_HAL_BUS_NUMBERS: kabi_hal_resource_kind = 3;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_hal_resource {
    pub kind: u32,
    pub slot: u32,
    pub flags: u32,
    pub reserved: u32,
    pub base: u64,
    pub size: u64,
}
impl Default for kabi_hal_resource {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_hal_resource>() == 32 && ::core::mem::align_of::<kabi_hal_resource>() == 8);
pub type kabi_hal_link = crate::c_uint;
pub const KABI_HAL_LINK_GPIO: kabi_hal_link = 0;
pub const KABI_HAL_LINK_I2C: kabi_hal_link = 1;
pub const KABI_HAL_LINK_SPI: kabi_hal_link = 2;
pub const KABI_HAL_LINK_UART: kabi_hal_link = 3;
pub const KABI_HAL_LINK_CSI2: kabi_hal_link = 4;
pub type kabi_hal_gpio_polarity = crate::c_uint;
pub const KABI_HAL_GPIO_ACTIVE_HIGH: kabi_hal_gpio_polarity = 0;
pub const KABI_HAL_GPIO_ACTIVE_LOW: kabi_hal_gpio_polarity = 1;
pub const KABI_HAL_GPIO_ACTIVE_BOTH: kabi_hal_gpio_polarity = 2;
pub type kabi_hal_gpio_pull = crate::c_uint;
pub const KABI_HAL_GPIO_PULL_DEFAULT: kabi_hal_gpio_pull = 0;
pub const KABI_HAL_GPIO_PULL_UP: kabi_hal_gpio_pull = 1;
pub const KABI_HAL_GPIO_PULL_DOWN: kabi_hal_gpio_pull = 2;
pub const KABI_HAL_GPIO_PULL_NONE: kabi_hal_gpio_pull = 3;
pub type kabi_hal_gpio_restriction = crate::c_uint;
pub const KABI_HAL_GPIO_IO_ANY: kabi_hal_gpio_restriction = 0;
pub const KABI_HAL_GPIO_IO_INPUT: kabi_hal_gpio_restriction = 1;
pub const KABI_HAL_GPIO_IO_OUTPUT: kabi_hal_gpio_restriction = 2;
pub const KABI_HAL_GPIO_IO_PRESERVE: kabi_hal_gpio_restriction = 3;
pub type kabi_hal_uart_parity = crate::c_uint;
pub const KABI_HAL_UART_PARITY_NONE: kabi_hal_uart_parity = 0;
pub const KABI_HAL_UART_PARITY_EVEN: kabi_hal_uart_parity = 1;
pub const KABI_HAL_UART_PARITY_ODD: kabi_hal_uart_parity = 2;
pub const KABI_HAL_UART_PARITY_MARK: kabi_hal_uart_parity = 3;
pub const KABI_HAL_UART_PARITY_SPACE: kabi_hal_uart_parity = 4;
pub type kabi_hal_state = crate::c_uint;
pub const KABI_HAL_UNBOUND: kabi_hal_state = 0;
pub const KABI_HAL_ATTACHING: kabi_hal_state = 1;
pub const KABI_HAL_RUNNING: kabi_hal_state = 2;
pub const KABI_HAL_FAILED: kabi_hal_state = 3;
pub const KABI_HAL_DETACHING: kabi_hal_state = 4;
pub const KABI_HAL_REMOVED: kabi_hal_state = 5;
pub const KABI_HAL_WAITING: kabi_hal_state = 6;
pub const KABI_HAL_RECOVERING: kabi_hal_state = 7;
pub const KABI_HAL_UNRECOVERED: kabi_hal_state = 8;
pub const KABI_HAL_HELD: kabi_hal_state = 9;
pub const KABI_HAL_REFUSED: kabi_hal_state = 10;
pub type kabi_hal_why = crate::c_uint;
pub const KABI_HAL_WHY_NONE: kabi_hal_why = 0;
pub const KABI_HAL_WHY_BUS_BUSY: kabi_hal_why = 1;
pub const KABI_HAL_WHY_GROUP_CLAIM: kabi_hal_why = 2;
pub const KABI_HAL_WHY_GROUP_KERNEL: kabi_hal_why = 3;
pub const KABI_HAL_WHY_RESETTING: kabi_hal_why = 4;
pub const KABI_HAL_WHY_INITIALIZING: kabi_hal_why = 5;
pub const KABI_HAL_WHY_PAUSED: kabi_hal_why = 6;
pub const KABI_HAL_WHY_NO_RESET: kabi_hal_why = 7;
pub const KABI_HAL_WHY_SCOPE_HOLDER: kabi_hal_why = 8;
pub const KABI_HAL_WHY_FIRMWARE_SLOT: kabi_hal_why = 9;
pub const KABI_HAL_WHY_MACHINE_BELOW: kabi_hal_why = 10;
pub const KABI_HAL_WHY_NO_ANSWER: kabi_hal_why = 11;
pub const KABI_HAL_WHY_RESET_NO_EFFECT: kabi_hal_why = 12;
pub const KABI_HAL_WHY_FIRMWARE_HELD: kabi_hal_why = 13;
pub const KABI_HAL_WHY_DMA_UNSAFE: kabi_hal_why = 14;
pub type kabi_hal_start = crate::c_uint;
pub const KABI_HAL_START_FIRMWARE: kabi_hal_start = 0;
pub const KABI_HAL_START_STOPPED: kabi_hal_start = 1;
pub const KABI_HAL_START_AFTER_FUNCTION_RESET: kabi_hal_start = 2;
pub const KABI_HAL_START_AFTER_BUS_RESET: kabi_hal_start = 3;
pub type kabi_hal_power = crate::c_uint;
pub const KABI_HAL_D0: kabi_hal_power = 0;
pub const KABI_HAL_D3HOT: kabi_hal_power = 1;
pub const KABI_HAL_D3COLD: kabi_hal_power = 2;
pub type kabi_hal_layer_place = crate::c_uint;
pub const KABI_HAL_LAYER_UPPER: kabi_hal_layer_place = 1;
pub const KABI_HAL_LAYER_LOWER: kabi_hal_layer_place = 2;
pub type kabi_hal_interrupt_way = crate::c_uint;
pub const KABI_HAL_IRQ_MESSAGE: kabi_hal_interrupt_way = 0;
pub const KABI_HAL_IRQ_LINE: kabi_hal_interrupt_way = 1;
pub const KABI_HAL_IRQ_GPIO: kabi_hal_interrupt_way = 2;
pub const KABI_HAL_IRQ_CHILD: kabi_hal_interrupt_way = 3;
#[repr(C, align(8))]
#[derive(Debug, Copy, Clone)]
pub struct kabi_hal_device {
    pub bytes: u32,
    pub id: u32,
    pub generation: u64,
    pub parent: u32,
    pub bus: u32,
    pub state: u32,
    pub reason: i32,
    pub power: u32,
    pub node: i32,
    pub prop_count: u32,
    pub offer_count: u32,
    pub depend_count: u32,
    pub connection_count: u32,
    pub layer_count: u32,
    pub interrupt_count: u32,
    pub byte_count: u32,
    pub name_at: u32,
    pub location_at: u32,
    pub driver_at: u32,
    pub reach: u32,
    pub why: u32,
    pub why_device: u32,
    pub driver_roles: u32,
    pub driver_caps: u64,
}
impl Default for kabi_hal_device {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_hal_device>() == 104 && ::core::mem::align_of::<kabi_hal_device>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_hal_interrupt_want {
    pub cpu: u32,
    pub node: i32,
}
impl Default for kabi_hal_interrupt_want {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_hal_interrupt_want>() == 8 && ::core::mem::align_of::<kabi_hal_interrupt_want>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_hal_peer_map {
    pub peer: u32,
    pub slot: u32,
    pub offset: u64,
    pub bytes: u64,
    pub access: u32,
    pub reserved: u32,
    pub device: u64,
}
impl Default for kabi_hal_peer_map {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_hal_peer_map>() == 40 && ::core::mem::align_of::<kabi_hal_peer_map>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_hal_pci_bar {
    pub address: u64,
    pub size: u64,
    pub flags: u32,
    pub reserved: u32,
}
impl Default for kabi_hal_pci_bar {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_hal_pci_bar>() == 24 && ::core::mem::align_of::<kabi_hal_pci_bar>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_hal_pci_info {
    pub target: u32,
    pub vendor: u16,
    pub device: u16,
    pub subsystem_vendor: u16,
    pub subsystem_id: u16,
    pub cls: u8,
    pub subcls: u8,
    pub progif: u8,
    pub revision: u8,
    pub msi_vectors: u32,
    pub msix_vectors: u32,
    pub upstream: u32,
    pub flags: u32,
    pub node: i32,
    pub link_speed: u8,
    pub link_width: u8,
    pub link_speed_max: u8,
    pub link_width_max: u8,
    pub dma_bits: u32,
    pub reach: u32,
    pub start: u32,
    pub reserved: u32,
    pub bar: [kabi_hal_pci_bar; 6],
}
impl Default for kabi_hal_pci_info {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_hal_pci_info>() == 200 && ::core::mem::align_of::<kabi_hal_pci_info>() == 8);
pub type kabi_usb_speed = crate::c_uint;
pub const KABI_USB_LOW: kabi_usb_speed = 0;
pub const KABI_USB_FULL: kabi_usb_speed = 1;
pub const KABI_USB_HIGH: kabi_usb_speed = 2;
pub const KABI_USB_GEN1X1: kabi_usb_speed = 3;
pub const KABI_USB_GEN1X2: kabi_usb_speed = 4;
pub const KABI_USB_GEN2X1: kabi_usb_speed = 5;
pub const KABI_USB_GEN2X2: kabi_usb_speed = 6;
pub type kabi_usb_endpoint_type = crate::c_uint;
pub const KABI_USB_CONTROL: kabi_usb_endpoint_type = 0;
pub const KABI_USB_ISOCHRONOUS: kabi_usb_endpoint_type = 1;
pub const KABI_USB_BULK: kabi_usb_endpoint_type = 2;
pub const KABI_USB_INTERRUPT: kabi_usb_endpoint_type = 3;
pub type kabi_usb_status = crate::c_uint;
pub const KABI_USB_DONE: kabi_usb_status = 0;
pub const KABI_USB_STALL: kabi_usb_status = 1;
pub const KABI_USB_ERROR: kabi_usb_status = 2;
pub const KABI_USB_CANCELLED: kabi_usb_status = 3;
pub const KABI_USB_GONE: kabi_usb_status = 4;
pub const KABI_USB_TIMEOUT: kabi_usb_status = 5;
pub const KABI_USB_MISSED: kabi_usb_status = 6;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct gfx_mask_span {
    pub x0: crate::c_int,
    pub x1: crate::c_int,
}
impl Default for gfx_mask_span {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<gfx_mask_span>() == 8 && ::core::mem::align_of::<gfx_mask_span>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct gfx_mask_clip {
    pub next: *const gfx_mask_clip,
    pub alpha: *const u8,
    pub x: crate::c_int,
    pub y: crate::c_int,
    pub w: crate::c_int,
    pub h: crate::c_int,
    pub pitch: crate::c_int,
    pub opaque: *const gfx_mask_span,
    pub repeat_at: crate::c_int,
    pub repeat_extra: crate::c_int,
}
impl Default for gfx_mask_clip {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<gfx_mask_clip>() == 56 && ::core::mem::align_of::<gfx_mask_clip>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct gfx_encode {
    pub rgb10: ::core::option::Option<unsafe extern "C" fn(*mut gfx_encode, u32) -> u32>,
    pub mix: *const u16,
    pub code: *const u16,
}
impl Default for gfx_encode {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<gfx_encode>() == 24 && ::core::mem::align_of::<gfx_encode>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct canvas_t {
    pub px: *mut u32,
    pub w: crate::c_int,
    pub h: crate::c_int,
    pub pitch: crate::c_int,
    pub format: u32,
    pub encode: *mut gfx_encode,
    pub cx0: crate::c_int,
    pub cy0: crate::c_int,
    pub cx1: crate::c_int,
    pub cy1: crate::c_int,
    pub mask_clip: *const gfx_mask_clip,
}
impl Default for canvas_t {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<canvas_t>() == 56 && ::core::mem::align_of::<canvas_t>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct nos_source {
    pub read: ::core::option::Option<unsafe extern "C" fn(*mut crate::c_void, u64, *mut crate::c_void, usize) -> crate::c_int>,
    pub context: *mut crate::c_void,
    pub bytes: u64,
}
impl Default for nos_source {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<nos_source>() == 24 && ::core::mem::align_of::<nos_source>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct nos_file_view {
    pub head: nos_file,
    pub tables: [nos_table; 10],
    pub present: [bool; 10],
    pub entries: [u64; 10],
}
impl Default for nos_file_view {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<nos_file_view>() == 472 && ::core::mem::align_of::<nos_file_view>() == 8);
pub type n_handle = i32;
pub type n_result = i64;
#[repr(C)]
#[derive(Debug)]
pub struct n_audio_stream {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct n_audio_capture {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct n_time_zone {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_time_zone_offset {
    pub seconds: i32,
    pub daylight_saving: i32,
    pub daylight: bool,
    pub abbreviation: [crate::c_char; 8],
}
impl Default for n_time_zone_offset {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_time_zone_offset>() == 20 && ::core::mem::align_of::<n_time_zone_offset>() == 4);
#[repr(C)]
#[derive(Debug)]
pub struct FILE {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_terminal_size {
    pub columns: u32,
    pub rows: u32,
}
impl Default for n_terminal_size {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_terminal_size>() == 8 && ::core::mem::align_of::<n_terminal_size>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_hal_ledger {
    pub generation: u64,
    pub devices: *mut *mut kabi_hal_device,
    pub count: u32,
    pub capacity: u32,
    pub scratch: *mut crate::c_void,
    pub scratch_bytes: usize,
}
impl Default for n_hal_ledger {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_hal_ledger>() == 40 && ::core::mem::align_of::<n_hal_ledger>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_nos_document {
    pub document: n_handle,
    pub source: nos_source,
    pub file: nos_file_view,
}
impl Default for n_nos_document {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_nos_document>() == 504 && ::core::mem::align_of::<n_nos_document>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_line_edit {
    pub text: *mut crate::c_char,
    pub size: usize,
    pub length: usize,
    pub cursor: usize,
}
impl Default for n_line_edit {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_line_edit>() == 32 && ::core::mem::align_of::<n_line_edit>() == 8);
pub type n_line_complete = unsafe extern "C" fn(*mut n_line_edit);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_net_connect_info {
    pub peer: kabi_net_ip,
    pub candidates: u32,
    pub attempts: u32,
    pub lookup_start: u64,
    pub lookup_end: u64,
    pub connect_start: u64,
}
impl Default for n_net_connect_info {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_net_connect_info>() == 56 && ::core::mem::align_of::<n_net_connect_info>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_net_ring_view {
    pub base: *const u8,
    pub bytes: u64,
    pub consumed: u64,
    pub produced: u64,
}
impl Default for n_net_ring_view {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_net_ring_view>() == 32 && ::core::mem::align_of::<n_net_ring_view>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct window {
    pub handle: n_handle,
    pub w: crate::c_int,
    pub h: crate::c_int,
    pub c: canvas_t,
    pub format: u32,
    pub transfer: u32,
    pub primaries: u32,
    pub pixels: *mut crate::c_void,
    pub flags: crate::c_int,
    pub q: [kabi_gui_event; 32],
    pub qn: crate::c_int,
    pub qi: crate::c_int,
    pub closed: bool,
    pub nsurf: crate::c_uint,
    pub surface: [*mut u32; 8],
    pub surface_bytes: usize,
    pub current: crate::c_int,
    pub presented: u64,
    pub scale_percent: u32,
    pub screen: u32,
    pub comp: *mut crate::c_void,
}
impl Default for window {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<window>() == 2528 && ::core::mem::align_of::<window>() == 8);
pub type window_t = window;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_input_device {
    pub info: kabi_input_device_info,
    pub id: [crate::c_char; 64],
    pub name: [crate::c_char; 128],
}
impl Default for n_input_device {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_input_device>() == 248 && ::core::mem::align_of::<n_input_device>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct wav {
    pub document: n_handle,
    pub tag: crate::c_int,
    pub channels: crate::c_int,
    pub bits: crate::c_int,
    pub block: crate::c_int,
    pub offset: u64,
    pub rate: u32,
    pub frames: u32,
    pub data_off: u32,
    pub data_len: u32,
    pub pos: u32,
    pub src: u32,
    pub step: u64,
    pub frac: u64,
    pub al: i32,
    pub ar: i32,
    pub bl: i32,
    pub br: i32,
    pub eof: bool,
    pub len: usize,
    pub at: usize,
    pub buf: [u8; 8192],
}
impl Default for wav {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<wav>() == 8304 && ::core::mem::align_of::<wav>() == 8);
pub type wav_problem = crate::c_uint;
pub const WAV_OK: wav_problem = 0;
pub const WAV_CANNOT_OPEN: wav_problem = 1;
pub const WAV_NOT_WAV: wav_problem = 2;
pub const WAV_NO_SOUND: wav_problem = 3;
pub const WAV_UNSUPPORTED: wav_problem = 4;
pub type kabi_document_window_kind = crate::c_uint;
pub const KABI_DOCUMENT_WINDOW_OPEN: kabi_document_window_kind = 1;
pub const KABI_DOCUMENT_WINDOW_SAVE: kabi_document_window_kind = 2;
pub const KABI_DOCUMENT_WINDOW_OPEN_MANY: kabi_document_window_kind = 3;
pub const KABI_DOCUMENT_WINDOW_FOLDER: kabi_document_window_kind = 4;
pub type kabi_services_op = crate::c_uint;
pub const KABI_SERVICES_LIST: kabi_services_op = 1;
pub const KABI_SERVICES_STATUS: kabi_services_op = 2;
pub const KABI_SERVICES_RESTART: kabi_services_op = 3;
pub const KABI_SERVICES_STOP: kabi_services_op = 4;
pub const KABI_SERVICES_WATCH: kabi_services_op = 5;
pub type kabi_service_state = crate::c_uint;
pub const KABI_SERVICE_STOPPED: kabi_service_state = 0;
pub const KABI_SERVICE_WAITING: kabi_service_state = 1;
pub const KABI_SERVICE_STARTING: kabi_service_state = 2;
pub const KABI_SERVICE_RUNNING: kabi_service_state = 3;
pub const KABI_SERVICE_BACKOFF: kabi_service_state = 4;
pub const KABI_SERVICE_FAILED: kabi_service_state = 5;
pub const KABI_SERVICE_ABSENT: kabi_service_state = 6;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_service_status {
    pub name: [crate::c_char; 64],
    pub argument: [crate::c_char; 16],
    pub program: [crate::c_char; 64],
    pub cls: u32,
    pub state: u32,
    pub restarts: u32,
    pub restarts_allowed: u32,
    pub app: i64,
    pub failure: i64,
    pub state_since: u64,
    pub last_end: kabi_app_end,
}
impl Default for kabi_service_status {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_service_status>() == 272 && ::core::mem::align_of::<kabi_service_status>() == 8);
pub type kabi_accounts_op = crate::c_uint;
pub const KABI_ACCOUNTS_LIST: kabi_accounts_op = 1;
pub const KABI_ACCOUNTS_SELF: kabi_accounts_op = 2;
pub const KABI_ACCOUNTS_CREATE: kabi_accounts_op = 3;
pub const KABI_ACCOUNTS_VERIFY: kabi_accounts_op = 4;
pub const KABI_ACCOUNTS_SET_CLASS: kabi_accounts_op = 5;
pub const KABI_ACCOUNTS_PREPARE: kabi_accounts_op = 6;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_account {
    pub user: u32,
    pub cls: u32,
    pub auto_login: u32,
    pub has_password: u32,
    pub name: [crate::c_char; 64],
    pub folder: [crate::c_char; 96],
}
impl Default for kabi_account {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_account>() == 176 && ::core::mem::align_of::<kabi_account>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_accounts_request {
    pub op: u32,
    pub user: u32,
    pub cls: u32,
    pub auto_login: u32,
    pub name: [crate::c_char; 64],
    pub password: [crate::c_char; 256],
}
impl Default for kabi_accounts_request {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_accounts_request>() == 336 && ::core::mem::align_of::<kabi_accounts_request>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_accounts_reply {
    pub result: i64,
    pub count: u32,
    pub reserved: u32,
    pub account: kabi_account,
}
impl Default for kabi_accounts_reply {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_accounts_reply>() == 192 && ::core::mem::align_of::<kabi_accounts_reply>() == 8);
pub type kabi_session_op = crate::c_uint;
pub const KABI_SESSION_END: kabi_session_op = 1;
pub type kabi_programs_op = crate::c_uint;
pub const KABI_PROGRAMS_LIST: kabi_programs_op = 1;
pub const KABI_PROGRAMS_CLAIMS: kabi_programs_op = 2;
pub const KABI_PROGRAMS_FOR_TYPE: kabi_programs_op = 3;
pub const KABI_PROGRAMS_CHOOSE: kabi_programs_op = 4;
pub const KABI_PROGRAMS_NAME: kabi_programs_op = 5;
pub const KABI_PROGRAMS_COMMANDS: kabi_programs_op = 6;
pub const KABI_PROGRAMS_PLACE: kabi_programs_op = 7;
pub type kabi_machine_op = crate::c_uint;
pub const KABI_MACHINE_POWER_OFF: kabi_machine_op = 1;
pub const KABI_MACHINE_REBOOT: kabi_machine_op = 2;
pub const KABI_MACHINE_SCREEN: kabi_machine_op = 3;
pub const KABI_MACHINE_SLEEP: kabi_machine_op = 4;
pub const KABI_MACHINE_HIBERNATE: kabi_machine_op = 5;
pub type kabi_network_op = crate::c_uint;
pub const KABI_NETWORK_RESOLVE: kabi_network_op = 1;
pub const KABI_NETWORK_LINKS: kabi_network_op = 2;
pub const KABI_NETWORK_RESOLVERS: kabi_network_op = 3;
pub type kabi_dns_status = crate::c_uint;
pub const KABI_DNS_OK: kabi_dns_status = 0;
pub const KABI_DNS_NXDOMAIN: kabi_dns_status = 1;
pub const KABI_DNS_NODATA: kabi_dns_status = 2;
pub const KABI_DNS_SERVFAIL: kabi_dns_status = 3;
pub const KABI_DNS_REFUSED: kabi_dns_status = 4;
pub const KABI_DNS_FORMAT: kabi_dns_status = 5;
pub const KABI_DNS_TIMEOUT: kabi_dns_status = 6;
pub const KABI_DNS_UNREACHABLE: kabi_dns_status = 7;
pub const KABI_DNS_CANCELLED: kabi_dns_status = 8;
pub const KABI_DNS_RESOURCE: kabi_dns_status = 9;
pub type kabi_link_state = crate::c_uint;
pub const KABI_LINK_ABSENT: kabi_link_state = 0;
pub const KABI_LINK_SEARCHING: kabi_link_state = 1;
pub const KABI_LINK_LEASED: kabi_link_state = 2;
pub const KABI_LINK_FIXED: kabi_link_state = 3;
pub type kabi_link6_state = crate::c_uint;
pub const KABI_LINK6_ABSENT: kabi_link6_state = 0;
pub const KABI_LINK6_SLAAC: kabi_link6_state = 1;
pub const KABI_LINK6_SEARCHING: kabi_link6_state = 2;
pub const KABI_LINK6_STATELESS: kabi_link6_state = 3;
pub const KABI_LINK6_LEASED: kabi_link6_state = 4;
pub const KABI_LINK6_FIXED: kabi_link6_state = 5;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_network_link {
    pub adapter: u32,
    pub state: u32,
    pub lease_seconds: u32,
    pub ntp_count: u32,
    pub state6: u32,
    pub lease6_seconds: u32,
}
impl Default for kabi_network_link {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_network_link>() == 24 && ::core::mem::align_of::<kabi_network_link>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct kabi_dns_result {
    pub version: u32,
    pub status: u32,
    pub count: u32,
    pub ttl: u32,
}
impl Default for kabi_dns_result {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<kabi_dns_result>() == 16 && ::core::mem::align_of::<kabi_dns_result>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_program {
    pub id: u32,
    pub flags: u32,
    pub name: *const crate::c_char,
    pub path: *const crate::c_char,
    pub icon: *const crate::c_char,
    pub identity: *const crate::c_char,
    pub arguments: *const *const crate::c_char,
    pub argument_count: u32,
}
impl Default for n_program {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_program>() == 56 && ::core::mem::align_of::<n_program>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_program_claim {
    pub id: u32,
    pub current: u32,
    pub type_: *const crate::c_char,
}
impl Default for n_program_claim {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_program_claim>() == 16 && ::core::mem::align_of::<n_program_claim>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_program_command {
    pub name: *const crate::c_char,
    pub path: *const crate::c_char,
    pub arguments: *const *const crate::c_char,
    pub argument_count: u32,
}
impl Default for n_program_command {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_program_command>() == 32 && ::core::mem::align_of::<n_program_command>() == 8);
#[repr(C)]
#[derive(Debug)]
pub struct n_net_lookup {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_net_answer {
    pub family: u32,
    pub status: u32,
    pub result: n_result,
    pub ttl: u32,
    pub count: u32,
    pub last: bool,
    pub addresses: *mut kabi_net_ip,
}
impl Default for n_net_answer {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_net_answer>() == 40 && ::core::mem::align_of::<n_net_answer>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_setting_watch {
    pub channel: n_handle,
    pub changes: *const u64,
}
impl Default for n_setting_watch {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_setting_watch>() == 16 && ::core::mem::align_of::<n_setting_watch>() == 8);
pub type time_t = i64;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct timespec {
    pub tv_sec: time_t,
    pub tv_nsec: crate::c_long,
}
impl Default for timespec {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<timespec>() == 16 && ::core::mem::align_of::<timespec>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct tm {
    pub tm_sec: crate::c_int,
    pub tm_min: crate::c_int,
    pub tm_hour: crate::c_int,
    pub tm_mday: crate::c_int,
    pub tm_mon: crate::c_int,
    pub tm_year: crate::c_int,
    pub tm_wday: crate::c_int,
    pub tm_yday: crate::c_int,
    pub tm_isdst: crate::c_int,
}
impl Default for tm {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<tm>() == 36 && ::core::mem::align_of::<tm>() == 4);
pub type clock_t = i64;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct n_locale {
    pub language: u32,
    pub region: u32,
    pub date_order: u32,
    pub clock_12: bool,
    pub point: crate::c_char,
    pub group: crate::c_char,
    pub tag: *const crate::c_char,
}
impl Default for n_locale {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<n_locale>() == 24 && ::core::mem::align_of::<n_locale>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct once_flag {
    pub state: crate::c_uint,
}
impl Default for once_flag {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<once_flag>() == 4 && ::core::mem::align_of::<once_flag>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct div_t {
    pub quot: crate::c_int,
    pub rem: crate::c_int,
}
impl Default for div_t {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<div_t>() == 8 && ::core::mem::align_of::<div_t>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct ldiv_t {
    pub quot: crate::c_long,
    pub rem: crate::c_long,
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
    pub quot: crate::c_longlong,
    pub rem: crate::c_longlong,
}
impl Default for lldiv_t {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<lldiv_t>() == 16 && ::core::mem::align_of::<lldiv_t>() == 8);
#[repr(C)]
#[derive(Debug)]
pub struct __nocturne_thrd {
    _unused: [u8; 0],
}
pub type thrd_t = *mut __nocturne_thrd;
pub type thrd_start_t = ::core::option::Option<unsafe extern "C" fn(*mut crate::c_void) -> crate::c_int>;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct mtx_t {
    pub state: u32,
    pub type_: crate::c_int,
    pub owner: crate::c_int,
    pub depth: crate::c_uint,
}
impl Default for mtx_t {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<mtx_t>() == 16 && ::core::mem::align_of::<mtx_t>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct cnd_t {
    pub sequence: u32,
}
impl Default for cnd_t {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<cnd_t>() == 4 && ::core::mem::align_of::<cnd_t>() == 4);
pub type tss_t = crate::c_uint;
pub type tss_dtor_t = ::core::option::Option<unsafe extern "C" fn(*mut crate::c_void)>;
pub type http_transport_phase = crate::c_uint;
pub const HTTP_PHASE_NONE: http_transport_phase = 0;
pub const HTTP_PHASE_RESOLVE: http_transport_phase = 1;
pub const HTTP_PHASE_CONNECT: http_transport_phase = 2;
pub const HTTP_PHASE_TLS: http_transport_phase = 3;
pub const HTTP_PHASE_HEADER: http_transport_phase = 4;
pub const HTTP_PHASE_BODY: http_transport_phase = 5;
pub const HTTP_PHASE_DONE: http_transport_phase = 6;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct http_transport_timing {
    pub resolve_ms: u64,
    pub connect_ms: u64,
    pub tls_ms: u64,
    pub first_header_ms: u64,
    pub header_ms: u64,
    pub body_ms: u64,
    pub tls_io_ms: u64,
    pub tls_other_ms: u64,
    pub phase: http_transport_phase,
}
impl Default for http_transport_timing {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<http_transport_timing>() == 72 && ::core::mem::align_of::<http_transport_timing>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct http_connection_timing {
    pub domain_lookup_start: u64,
    pub domain_lookup_end: u64,
    pub connect_start: u64,
    pub connect_end: u64,
    pub secure_connection_start: u64,
    pub protocol: [crate::c_char; 16],
}
impl Default for http_connection_timing {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<http_connection_timing>() == 56 && ::core::mem::align_of::<http_connection_timing>() == 8);
pub type web_url_result = crate::c_int;
pub const WEB_URL_OOM: web_url_result = -2;
pub const WEB_URL_INVALID: web_url_result = -1;
pub const WEB_URL_OPAQUE: web_url_result = 0;
pub const WEB_URL_TUPLE: web_url_result = 1;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct http_target {
    pub tls: bool,
    pub port: u16,
    pub host: *mut crate::c_char,
    pub authority: *mut crate::c_char,
    pub path: *mut crate::c_char,
}
impl Default for http_target {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<http_target>() == 32 && ::core::mem::align_of::<http_target>() == 8);
pub type http_body_cb = ::core::option::Option<unsafe extern "C" fn(*mut crate::c_void, *const crate::c_char, usize) -> crate::c_int>;
pub type http_header_cb = ::core::option::Option<unsafe extern "C" fn(*mut crate::c_void, *const crate::c_char, usize) -> crate::c_int>;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct http_req {
    pub method: *const crate::c_char,
    pub url: *const crate::c_char,
    pub headers: *const crate::c_char,
    pub body: *const crate::c_void,
    pub body_len: usize,
    pub timeout_ms: crate::c_int,
    pub on_body: http_body_cb,
    pub ctx: *mut crate::c_void,
    pub on_header: http_header_cb,
}
impl Default for http_req {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<http_req>() == 72 && ::core::mem::align_of::<http_req>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct http_resp {
    pub status: crate::c_int,
    pub headers: [crate::c_char; 4096],
    pub body: *mut crate::c_char,
    pub body_len: usize,
    pub error: [crate::c_char; 160],
    pub status_text: [crate::c_char; 256],
    pub headers_full: *mut crate::c_char,
    pub headers_len: usize,
    pub status_text_full: *mut crate::c_char,
}
impl Default for http_resp {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<http_resp>() == 4560 && ::core::mem::align_of::<http_resp>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct http_stream_hooks {
    pub headers: ::core::option::Option<unsafe extern "C" fn(*mut crate::c_void, *const http_resp) -> crate::c_int>,
    pub upload: ::core::option::Option<unsafe extern "C" fn(*mut crate::c_void, usize, usize) -> crate::c_int>,
    pub cancel: n_handle,
}
impl Default for http_stream_hooks {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<http_stream_hooks>() == 24 && ::core::mem::align_of::<http_stream_hooks>() == 8);
pub type http_error_kind = crate::c_uint;
pub const HTTP_ERR_NONE: http_error_kind = 0;
pub const HTTP_ERR_DNS_TEMP: http_error_kind = 1;
pub const HTTP_ERR_DNS_NOT_FOUND: http_error_kind = 2;
pub const HTTP_ERR_CONNECT: http_error_kind = 3;
pub const HTTP_ERR_TIMEOUT: http_error_kind = 4;
pub const HTTP_ERR_RESET: http_error_kind = 5;
pub const HTTP_ERR_PROTOCOL: http_error_kind = 6;
pub const HTTP_ERR_TLS_VERIFY: http_error_kind = 7;
pub const HTTP_ERR_CANCELLED: http_error_kind = 8;
pub const HTTP_ERR_NO_MEMORY: http_error_kind = 9;
pub const HTTP_ERR_IO: http_error_kind = 10;
pub const HTTP_ERR_UNPROCESSED: http_error_kind = 11;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct http_transport_result {
    pub error: http_error_kind,
    pub phase: http_transport_phase,
    pub request_bytes_sent: usize,
    pub response_bytes_received: usize,
    pub reused: bool,
    pub request_unprocessed: bool,
    pub connection_id: u64,
    pub stream_id: u32,
    pub http2: bool,
    pub connection: http_connection_timing,
    pub request_start: u64,
    pub first_interim_response_start: u64,
    pub final_response_start: u64,
    pub encoded_body_size: u64,
    pub content_encoding: [crate::c_char; 16],
}
impl Default for http_transport_result {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<http_transport_result>() == 152 && ::core::mem::align_of::<http_transport_result>() == 8);
pub type http_cache_state = crate::c_uint;
pub const HTTP_CACHE_STATE_NONE: http_cache_state = 0;
pub const HTTP_CACHE_STATE_LOCAL: http_cache_state = 1;
pub const HTTP_CACHE_STATE_VALIDATED: http_cache_state = 2;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct http_fetch_timing {
    pub valid: bool,
    pub connection_valid: bool,
    pub timing_allow_passed: bool,
    pub redirect_same_origin: bool,
    pub navigation_redirects_exposed: bool,
    pub cache_state: u8,
    pub redirect_count: u32,
    pub start_time: u64,
    pub redirect_start: u64,
    pub redirect_end: u64,
    pub post_redirect_start: u64,
    pub connection: http_connection_timing,
    pub final_network_request_start: u64,
    pub first_interim_network_response_start: u64,
    pub final_network_response_start: u64,
    pub end_time: u64,
    pub encoded_body_size: u64,
    pub decoded_body_size: u64,
    pub content_encoding: [crate::c_char; 16],
    pub server_timing: *mut crate::c_char,
}
impl Default for http_fetch_timing {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<http_fetch_timing>() == 176 && ::core::mem::align_of::<http_fetch_timing>() == 8);
pub type fexcept_t = crate::c_ushort;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct fenv_t {
    pub x87_control: crate::c_ushort,
    pub x87_status: crate::c_ushort,
    pub mxcsr: crate::c_uint,
}
impl Default for fenv_t {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<fenv_t>() == 8 && ::core::mem::align_of::<fenv_t>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct femode_t {
    pub x87_control: crate::c_ushort,
    pub mxcsr: crate::c_uint,
}
impl Default for femode_t {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<femode_t>() == 8 && ::core::mem::align_of::<femode_t>() == 4);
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
pub type __nocturne_wchar_t = crate::c_int;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct lconv {
    pub decimal_point: *mut crate::c_char,
    pub thousands_sep: *mut crate::c_char,
    pub grouping: *mut crate::c_char,
    pub mon_decimal_point: *mut crate::c_char,
    pub mon_thousands_sep: *mut crate::c_char,
    pub mon_grouping: *mut crate::c_char,
    pub positive_sign: *mut crate::c_char,
    pub negative_sign: *mut crate::c_char,
    pub currency_symbol: *mut crate::c_char,
    pub int_curr_symbol: *mut crate::c_char,
    pub frac_digits: crate::c_char,
    pub p_cs_precedes: crate::c_char,
    pub n_cs_precedes: crate::c_char,
    pub p_sep_by_space: crate::c_char,
    pub n_sep_by_space: crate::c_char,
    pub p_sign_posn: crate::c_char,
    pub n_sign_posn: crate::c_char,
    pub int_frac_digits: crate::c_char,
    pub int_p_cs_precedes: crate::c_char,
    pub int_n_cs_precedes: crate::c_char,
    pub int_p_sep_by_space: crate::c_char,
    pub int_n_sep_by_space: crate::c_char,
    pub int_p_sign_posn: crate::c_char,
    pub int_n_sign_posn: crate::c_char,
}
impl Default for lconv {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<lconv>() == 96 && ::core::mem::align_of::<lconv>() == 8);
pub type jmp_buf = [crate::c_long; 8];
pub type sig_atomic_t = crate::c_int;
pub type __n_signal_handler = ::core::option::Option<unsafe extern "C" fn(crate::c_int)>;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct fpos_t {
    pub offset: crate::c_longlong,
}
impl Default for fpos_t {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<fpos_t>() == 8 && ::core::mem::align_of::<fpos_t>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct mbstate_t {
    pub __value: u32,
    pub __need: crate::c_uchar,
    pub __low: crate::c_uchar,
    pub __high: crate::c_uchar,
    pub __give: crate::c_uchar,
}
impl Default for mbstate_t {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<mbstate_t>() == 8 && ::core::mem::align_of::<mbstate_t>() == 4);
pub type wint_t = crate::c_int;
pub type char8_t = crate::c_uchar;
pub type char16_t = uint_least16_t;
pub type char32_t = uint_least32_t;
pub type wctype_t = crate::c_int;
pub type wctrans_t = crate::c_int;
#[repr(C)]
#[derive(Debug)]
pub struct __va_list_tag {
    _unused: [u8; 0],
}
unsafe extern "C" {
    pub fn malloc_usage(heap: *mut usize, used: *mut usize);
    pub fn n_memory_reserve(bytes: usize, align: usize, access: crate::c_int, flags: u32, memory: *mut *mut crate::c_void) -> n_result;
    pub fn n_memory_commit(addr: *mut crate::c_void, bytes: usize, access: crate::c_int) -> n_result;
    pub fn n_memory_decommit(addr: *mut crate::c_void, bytes: usize) -> n_result;
    pub fn n_memory_protect(addr: *mut crate::c_void, bytes: usize, access: crate::c_int) -> n_result;
    pub fn n_memory_written(addr: *mut crate::c_void, bytes: usize, bits: *mut u64, flags: u32) -> n_result;
    pub fn n_memory_release(addr: *mut crate::c_void, bytes: usize) -> n_result;
    pub fn n_code_create(reservation: *mut crate::c_void, bytes: usize, code: *mut n_handle) -> n_result;
    pub fn n_code_install(code: n_handle, install: *const kabi_code_install) -> n_result;
    pub fn n_code_remove(code: n_handle, offset: usize, bytes: usize) -> n_result;
    pub fn n_code_place(code: *const crate::c_void, bytes: usize, at: *mut *mut crate::c_void) -> n_result;
    pub fn n_memory_address_end() -> u64;
    pub fn n_image_load(document: n_handle, table: n_handle, provider: *const crate::c_char, major: u32, minor: u32, image: *mut *const kabi_image) -> n_result;
    pub fn n_image_load_dependency(document: n_handle, table: n_handle, image: *mut *const kabi_image) -> n_result;
    pub fn n_extension_load(point: *const crate::c_char, major: u32, key: *const crate::c_char, image: *mut *const kabi_image) -> n_result;
    pub fn n_image_failure(out: *mut kabi_link_failure) -> n_result;
    pub fn n_binding_table_create(under: u32, documents: *const n_handle, count: usize) -> n_handle;
    pub fn n_image_users(document: n_handle, ids: *mut i64, max: usize) -> n_result;
    pub fn n_image_symbol(image: *const kabi_image, provider: *const crate::c_char, name: *const crate::c_char) -> *mut crate::c_void;
    pub fn n_image_for_address(address: *const crate::c_void) -> *const kabi_image;
    pub fn n_image_for_provider(name: *const crate::c_char, major: u32) -> *const kabi_image;
    pub fn n_image_prepare(ranges: *const kabi_image_range, count: usize) -> n_result;
    pub fn n_image_release(ranges: *const kabi_image_range, count: usize) -> n_result;
    pub fn n_process_built(name: *const crate::c_char, major: u32) -> n_result;
    pub fn n_tls_module_create(bytes: usize, align: usize, initial: *const crate::c_void, initial_bytes: usize) -> n_result;
    pub fn __nos_tls_resolve();
    pub fn n_tls_module_release(number: u32) -> n_result;
    pub fn n_shared_create(bytes: usize) -> n_handle;
    pub fn n_shared_reserve(bytes: usize) -> n_handle;
    pub fn n_shared_map(shared: n_handle, bytes: usize, access: crate::c_int, mapping: *mut *mut crate::c_void) -> n_result;
    pub fn n_result_text(r: n_result) -> *const crate::c_char;
    pub fn n_handle_close(h: n_handle) -> n_result;
    pub fn n_handle_kind(h: n_handle) -> n_result;
    pub fn n_handle_duplicate(h: n_handle) -> n_handle;
    pub fn n_document_open(path: *const crate::c_char, access: crate::c_int) -> n_handle;
    pub fn n_document_read_at(h: n_handle, offset: u64, buf: *mut crate::c_void, n: usize) -> n_result;
    pub fn n_document_write_at(h: n_handle, offset: u64, buf: *const crate::c_void, n: usize) -> n_result;
    pub fn n_document_size(h: n_handle) -> n_result;
    pub fn n_document_info(h: n_handle, out: *mut kabi_entry) -> n_result;
    pub fn n_document_set_size(h: n_handle, size: u64) -> n_result;
    pub fn n_document_set_modified(h: n_handle, wall_ns: i64) -> n_result;
    pub fn n_document_claim(h: n_handle, how: crate::c_int, wait: bool) -> n_result;
    pub fn n_document_release(h: n_handle) -> n_result;
    pub fn n_document_claim_range(h: n_handle, offset: u64, length: u64, how: crate::c_int, wait: bool) -> n_result;
    pub fn n_document_release_range(h: n_handle, offset: u64, length: u64) -> n_result;
    pub fn n_document_memory(h: n_handle, region: u32, bytes: usize, create: bool) -> n_handle;
    pub fn n_document_map(h: n_handle, offset: u64, bytes: usize) -> n_handle;
    pub fn n_document_commit(h: n_handle, how: crate::c_int) -> n_result;
    pub fn n_document_save(path: *const crate::c_char, data: *const crate::c_void, size: usize) -> n_result;
    pub fn n_document_append(path: *const crate::c_char, data: *const crate::c_void, size: usize) -> n_result;
    pub fn n_document_load(path: *const crate::c_char, data: *mut *mut crate::c_void, size: *mut usize) -> n_result;
    pub fn n_entry_info(path: *const crate::c_char, out: *mut kabi_entry) -> n_result;
    pub fn n_store_space(out: *mut kabi_store_space) -> n_result;
    pub fn n_entry_remove(path: *const crate::c_char) -> n_result;
    pub fn n_entry_set_owner(path: *const crate::c_char, user: u32) -> n_result;
    pub fn n_entry_set_modified(path: *const crate::c_char, wall_ns: i64) -> n_result;
    pub fn n_entry_move(from: *const crate::c_char, to: *const crate::c_char) -> n_result;
    pub fn n_entry_replace(from: *const crate::c_char, to: *const crate::c_char) -> n_result;
    pub fn n_entry_watch(path: *const crate::c_char, what: u32) -> n_handle;
    pub fn n_folder_create(path: *const crate::c_char) -> n_result;
    pub fn n_folder_list(path: *const crate::c_char, out: *mut kabi_entry, max: usize, start: u64) -> n_result;
    pub fn n_folder_entries(path: *const crate::c_char, out: *mut *mut kabi_entry) -> n_result;
    pub fn n_channel_pair(out: *mut n_handle) -> n_result;
    pub fn n_channel_send(h: n_handle, data: *const crate::c_void, n: usize, attach: n_handle) -> n_result;
    pub fn n_channel_receive(h: n_handle, buf: *mut crate::c_void, cap: usize, flags: crate::c_int, attached: *mut n_handle) -> n_result;
    pub fn n_channel_receive_from(h: n_handle, buf: *mut crate::c_void, cap: usize, flags: crate::c_int, message: *mut kabi_channel_message) -> n_result;
    pub fn n_identity_self(out: *mut kabi_identity) -> n_result;
    pub fn n_channel_peer(channel: n_handle, out: *mut kabi_identity) -> n_result;
    pub fn n_program_identity(out: *mut crate::c_char, bytes: usize) -> n_result;
    pub fn n_generation_open(user: u32, part: u32) -> n_handle;
    pub fn n_generation_watch() -> n_handle;
    pub fn n_package_file_create(cap: n_handle) -> n_handle;
    pub fn n_package_file_seal(cap: n_handle, document: n_handle, expected: *const kabi_package_hash) -> n_handle;
    pub fn n_package_file_open(cap: n_handle, hash: *const kabi_package_hash) -> n_handle;
    pub fn n_package_file_repair(cap: n_handle, hash: *const kabi_package_hash, document: n_handle) -> n_result;
    pub fn n_package_file_remove(cap: n_handle, hash: *const kabi_package_hash) -> n_result;
    pub fn n_package_file_list(cap: n_handle, after: *const kabi_package_hash, out: *mut kabi_package_hash, max: usize) -> n_result;
    pub fn n_generation_install(cap: n_handle, documents: *const kabi_package_hash, count: usize, missing: *mut kabi_package_hash, keep: u64) -> n_result;
    pub fn n_generation_list(cap: n_handle, user: u32, out: *mut kabi_generation_item, max: usize) -> n_result;
    pub fn n_generation_scopes(cap: n_handle, users: *mut u32, max: usize) -> n_result;
    pub fn n_cap_derive(cap: n_handle, kind: kabi_cap) -> n_handle;
    pub fn n_cap_kind(cap: n_handle) -> n_result;
    pub fn n_cap_find(kind: kabi_cap) -> n_handle;
    pub fn n_caps_list(out: *mut i32) -> usize;
    pub fn n_inlet_connect(inlet: n_handle) -> n_handle;
    pub fn n_inlet_accept(inlet: n_handle, flags: crate::c_int) -> n_handle;
    pub fn n_service_connect(name: *const crate::c_char) -> n_handle;
    pub fn n_service_listen(name: *const crate::c_char) -> n_handle;
    pub fn n_service_register(service_root: n_handle) -> n_handle;
    pub fn n_app_launch(path: *const crate::c_char, launch: *const kabi_launch) -> n_handle;
    pub fn n_launch_terminal(launch: *const kabi_launch) -> u32;
    pub fn n_app_result(app: n_handle, deadline: u64, end: *mut kabi_app_end) -> n_result;
    pub fn n_app_end_text(out: *mut crate::c_char, cap: usize, end: *const kabi_app_end) -> usize;
    pub fn n_app_abort(from: usize) -> !;
    pub fn n_app_stop(app: n_handle, flags: crate::c_int) -> n_result;
    pub fn n_app_self() -> n_result;
    pub fn n_app_parent() -> n_result;
    pub fn n_app_open(id: i64) -> n_handle;
    pub fn n_system_log_open() -> n_handle;
    pub fn n_app_id(app: n_handle) -> n_result;
    pub fn n_app_ended(id: i64) -> bool;
    pub fn n_app_info(app: n_handle, out: *mut kabi_app_info) -> n_result;
    pub fn n_app_stats(app: n_handle, out: *mut kabi_app_stats) -> n_result;
    pub fn n_app_children(ids: *mut i64, max: usize) -> n_result;
    pub fn n_thread_state(thread: crate::c_int) -> n_result;
    pub fn n_hal_claim(cap: n_handle, device: u32, driver: *const crate::c_char) -> n_handle;
    pub fn n_hal_claim_wait(cap: n_handle, device: u32, driver: *const crate::c_char) -> n_handle;
    pub fn n_hal_end_dirty(claim: n_handle) -> n_result;
    pub fn n_hal_claim_resources(claim: n_handle, out: *mut kabi_hal_resource, max: usize) -> n_result;
    pub fn n_hal_map(claim: n_handle, slot: u32) -> n_handle;
    pub fn n_hal_interrupts(claim: n_handle, wants: *const kabi_hal_interrupt_want, count: u32) -> n_result;
    pub fn n_hal_interrupt_take(claim: n_handle, deadline: u64, settled: *const u64, bits: *mut u64, words: u32) -> n_result;
    pub fn n_hal_bus_call(claim: n_handle, op: u32, in_: *const crate::c_void, in_size: usize, out: *mut crate::c_void, out_size: usize) -> n_result;
    pub fn n_hal_offer(claim: n_handle, kind: u32, instance: u32, label: *const crate::c_char) -> n_result;
    pub fn n_hal_offer_withdraw(claim: n_handle, kind: u32, instance: u32) -> n_result;
    pub fn n_hal_power_wait(claim: n_handle, deadline: u64) -> n_result;
    pub fn n_hal_power_done(claim: n_handle, ok: bool) -> n_result;
    pub fn n_hal_acpi_eval(claim: n_handle, node: u32, name: *const crate::c_char, args: *const kabi_acpi_value, nargs: u32, data: *const crate::c_void, data_size: usize, out: *mut crate::c_void, out_size: usize) -> n_result;
    pub fn n_hal_acpi_notify_take(claim: n_handle, deadline: u64, out: *mut kabi_hal_acpi_notify) -> n_result;
    pub fn n_hal_peer_offer(claim: n_handle, slot: u32, offset: u64, bytes: u64, access: u32) -> n_result;
    pub fn n_hal_peer_withdraw(claim: n_handle, slot: u32, offset: u64) -> n_result;
    pub fn n_hal_peer_map(claim: n_handle, map: *mut kabi_hal_peer_map) -> n_handle;
    pub fn n_hal_pci_info(claim: n_handle, out: *mut kabi_hal_pci_info) -> n_result;
    pub fn n_hal_pci_config_read(claim: n_handle, target: u64, offset: u32, width: u32) -> n_result;
    pub fn n_hal_pci_config_write(claim: n_handle, offset: u32, width: u32, value: u32) -> n_result;
    pub fn n_display_driver_add(claim: n_handle, info: *const kabi_display_driver_info) -> n_handle;
    pub fn n_display_driver_connector(driver: n_handle, connector: u32, link: *const kabi_display_link, edid: *const crate::c_void, edid_bytes: usize) -> n_result;
    pub fn n_display_driver_connector_add(driver: n_handle, branch: *const kabi_display_branch) -> n_result;
    pub fn n_display_driver_connector_remove(driver: n_handle, connector: u32) -> n_result;
    pub fn n_display_driver_take(driver: n_handle, out: *mut kabi_display_request, bytes: usize, deadline: u64) -> n_result;
    pub fn n_display_driver_answer(driver: n_handle, number: u64, result: n_result, place: *const kabi_display_buffer_place) -> n_result;
    pub fn n_display_driver_events(driver: n_handle, events: *const kabi_display_event, count: usize) -> n_result;
    pub fn n_hid_add(claim: n_handle, info: *const kabi_hid_device_info) -> n_handle;
    pub fn n_hid_reports(hid: n_handle, reports: *const crate::c_void, bytes: usize) -> n_result;
    pub fn n_hid_take(hid: n_handle, out: *mut kabi_hid_request, bytes: usize, deadline: u64) -> n_result;
    pub fn n_hid_answer(hid: n_handle, number: u64, result: n_result, report: *const crate::c_void, bytes: usize) -> n_result;
    pub fn n_audio_port_add(claim: n_handle, spec: *const kabi_audio_port_spec) -> n_handle;
    pub fn n_audio_port_take(port: n_handle, out: *mut kabi_audio_port_want) -> n_result;
    pub fn n_audio_port_period(port: n_handle, position: *const kabi_audio_port_position) -> n_result;
    pub fn n_audio_port_state(port: n_handle, state: *const kabi_audio_port_state) -> n_result;
    pub fn n_net_driver_add(claim: n_handle, info: *const kabi_net_driver_info, area: *mut n_handle) -> n_handle;
    pub fn n_net_driver_kick(driver: n_handle) -> n_result;
    pub fn n_net_driver_link(driver: n_handle, up: bool, speed: u64) -> n_result;
    pub fn n_dma_create(claim: n_handle, bytes: usize, bits: crate::c_uint, flags: u32, node: i32) -> n_handle;
    pub fn n_dma_addresses(shared: n_handle, first_page: usize, out: *mut u64, count: usize) -> n_result;
    pub fn n_cpu_write_combining_drain();
    pub fn n_cpu_cache_write_back(p: *const crate::c_void, bytes: usize);
    pub fn n_shared_view(shared: n_handle, offset: usize, bytes: usize, cache: u32) -> n_handle;
    pub fn n_shared_view_access(shared: n_handle, offset: usize, bytes: usize, cache: u32, access: u32) -> n_handle;
    pub fn n_shared_compose(ranges: *const kabi_shared_range, count: usize, access: u32) -> n_handle;
    pub fn n_shared_revoke(view: n_handle) -> n_result;
    pub fn n_pager_create(bytes: usize, memory: *mut n_handle) -> n_handle;
    pub fn n_pager_take(pager: n_handle, out: *mut kabi_pager_fault, max: usize, deadline: u64) -> n_result;
    pub fn n_pager_supply(pager: n_handle, runs: *const kabi_pager_supply, count: usize) -> n_result;
    pub fn n_pager_revoke(pager: n_handle, offset: u64, bytes: u64, access: u32) -> n_result;
    pub fn n_pager_fail(pager: n_handle, offset: u64, bytes: u64) -> n_result;
    pub fn n_audio_open(format: *const kabi_audio_format, out: *mut *mut n_audio_stream) -> n_result;
    pub fn n_audio_submit(stream: *mut n_audio_stream, frames: *const crate::c_void, count: usize, flags: u32) -> n_result;
    pub fn n_audio_status(stream: *mut n_audio_stream, out: *mut kabi_audio_status) -> n_result;
    pub fn n_audio_flush(stream: *mut n_audio_stream) -> n_result;
    pub fn n_audio_close(stream: *mut n_audio_stream);
    pub fn n_audio_outputs(out: *mut *mut kabi_audio_output) -> n_result;
    pub fn n_audio_inputs(out: *mut *mut kabi_audio_output) -> n_result;
    pub fn n_audio_output_label(list: *const kabi_audio_output, bytes: usize, o: *const kabi_audio_output, out: *mut crate::c_char, cap: usize);
    pub fn n_audio_output_name() -> *mut crate::c_char;
    pub fn n_audio_input_name() -> *mut crate::c_char;
    pub fn n_audio_capture_open(format: *const kabi_audio_format, out: *mut *mut n_audio_capture) -> n_result;
    pub fn n_audio_capture_start(capture: *mut n_audio_capture) -> n_result;
    pub fn n_audio_capture_stop(capture: *mut n_audio_capture) -> n_result;
    pub fn n_audio_capture_read(capture: *mut n_audio_capture, frames: *mut crate::c_void, count: usize, flags: u32) -> n_result;
    pub fn n_audio_capture_status(capture: *mut n_audio_capture, out: *mut kabi_audio_capture_status) -> n_result;
    pub fn n_audio_capture_close(capture: *mut n_audio_capture);
    pub fn n_audio_permits(out: *mut *mut kabi_audio_permit) -> n_result;
    pub fn n_audio_permit(user: u32, program: u64, state: u32) -> n_result;
    pub fn n_audio_output_watch() -> n_handle;
    pub fn n_audio_output_watch_take(watch: n_handle) -> n_result;
    pub fn n_audio_device_list(cap: n_handle, out: *mut crate::c_void, bytes: usize) -> n_result;
    pub fn n_audio_device_open(cap: n_handle, id: u32, format: *const kabi_audio_device_format, ring: *mut kabi_audio_device_ring) -> n_handle;
    pub fn n_audio_device_run(stream: n_handle, run: crate::c_int) -> n_result;
    pub fn n_audio_device_status(stream: n_handle, out: *mut kabi_audio_device_status) -> n_result;
    pub fn n_audio_device_route(stream: n_handle, id: u32) -> n_result;
    pub fn n_audio_device_watch(cap: n_handle) -> n_handle;
    pub fn n_settings_apply(cap: n_handle, domain: u32, key: u32, value: *const crate::c_void, size: usize) -> n_result;
    pub fn n_settings_effective(domain: u32, key: u32, out: *mut crate::c_void, cap: usize) -> n_result;
    pub fn n_settings_describe(domain: u32, key: u32, out: *mut kabi_setting_desc) -> n_result;
    pub fn n_settings_watch(domain: u32) -> n_handle;
    pub fn n_watch_take(watch: n_handle) -> n_result;
    pub fn n_events_create() -> n_handle;
    pub fn n_events_watch(q: n_handle, h: n_handle, interest: u32, token: u64) -> n_result;
    pub fn n_events_watch_address(q: n_handle, address: *mut u32, expected: u32, token: u64) -> n_result;
    pub fn n_events_timer(q: n_handle, due: u64, period: u64, token: u64) -> n_result;
    pub fn n_events_unwatch(q: n_handle, token: u64) -> n_result;
    pub fn n_events_wait(q: n_handle, out: *mut kabi_event, max: usize, deadline: u64) -> n_result;
    pub fn n_clock_monotonic() -> u64;
    pub fn n_clock_boot() -> u64;
    pub fn n_clock_wall() -> i64;
    pub fn n_clock_tsc_hz() -> u64;
    pub fn n_clock_after(ns: u64) -> u64;
    pub fn n_clock_machine_offset(zone: *mut i32) -> i64;
    pub fn n_clock_watch() -> n_handle;
    pub fn n_time_zone_user() -> *const n_time_zone;
    pub fn n_time_zone_find(name: *const crate::c_char) -> *const n_time_zone;
    pub fn n_time_zone_name_at(index: usize) -> *const crate::c_char;
    pub fn n_time_zone_name(zone: *const n_time_zone) -> *const crate::c_char;
    pub fn n_time_zone_offset(zone: *const n_time_zone, utc_seconds: i64, out: *mut n_time_zone_offset);
    pub fn n_time_zone_instants(zone: *const n_time_zone, local_seconds: i64, out: *mut i64) -> usize;
    pub fn n_time_zone_transition_after(zone: *const n_time_zone, utc_seconds: i64) -> i64;
    pub fn n_time_zone_listed(index: usize) -> *const n_time_zone;
    pub fn n_time_zone_countries(zone: *const n_time_zone) -> *const crate::c_char;
    pub fn n_app_cpu_ns() -> u64;
    pub fn n_app_memory() -> u64;
    pub fn n_sleep_until(deadline: u64);
    pub fn n_random(buf: *mut crate::c_void, n: usize) -> n_result;
    pub fn n_path_is_complete(path: *const crate::c_char) -> bool;
    pub fn n_path_join(folder: *const crate::c_char, name: *const crate::c_char, out: *mut crate::c_char, cap: usize) -> n_result;
    pub fn n_path_complete(name: *const crate::c_char, out: *mut crate::c_char, cap: usize) -> n_result;
    pub fn n_folder() -> *const crate::c_char;
    pub fn n_program_path() -> *const crate::c_char;
    pub fn n_folder_set(name: *const crate::c_char) -> n_result;
    pub fn n_path_name(path: *const crate::c_char) -> *const crate::c_char;
    pub fn n_path_from_url(url: *const crate::c_char, out: *mut crate::c_char, cap: usize) -> n_result;
    pub fn n_path_to_url(path: *const crate::c_char, out: *mut crate::c_char, cap: usize) -> n_result;
    pub fn n_user_folder() -> *const crate::c_char;
    pub fn n_temp_folder() -> *const crate::c_char;
    pub fn n_app_data_folder(out: *mut crate::c_char, cap: usize) -> n_result;
    pub fn n_input() -> n_handle;
    pub fn n_output() -> n_handle;
    pub fn n_log() -> n_handle;
    pub fn n_terminal(h: n_handle) -> bool;
    pub fn n_stream_handle(stream: *mut FILE) -> n_handle;
    pub fn n_terminal_size(h: n_handle, out: *mut n_terminal_size) -> n_result;
    pub fn n_interrupts() -> n_handle;
    pub fn n_interrupts_take() -> bool;
    pub fn n_interrupts_claim();
    pub fn n_interrupts_release();
    pub fn n_arguments(count: *mut crate::c_int) -> *mut *mut crate::c_char;
    pub fn n_environment() -> *const *mut crate::c_char;
    pub fn n_process_list(out: *mut kabi_procinfo, max: crate::c_int) -> n_result;
    pub fn n_processes(out: *mut *mut kabi_procinfo) -> n_result;
    pub fn n_machine_info(si: *mut kabi_sysinfo) -> n_result;
    pub fn cpu_info(info: *mut kabi_cpuinfo) -> n_result;
    pub fn n_cpu_interrupts(out: *mut kabi_cpu_interrupts, max: u32) -> n_result;
    pub fn thread_create(fn_: ::core::option::Option<unsafe extern "C" fn(*mut crate::c_void)>, arg: *mut crate::c_void) -> n_result;
    pub fn thread_create_sized(fn_: ::core::option::Option<unsafe extern "C" fn(*mut crate::c_void)>, arg: *mut crate::c_void, stack_bytes: usize) -> n_result;
    pub fn thread_join(tid: crate::c_int) -> n_result;
    pub fn thread_detach(tid: crate::c_int) -> n_result;
    pub fn n_thread_name(name: *const crate::c_char) -> n_result;
    pub fn thread_exit() -> !;
    pub fn thread_id() -> crate::c_int;
    pub fn n_thread_schedule(tid: crate::c_int, schedule: u32, value: u64) -> n_result;
    pub fn n_thread_schedule_deadline(cap: n_handle, tid: crate::c_int, period_ns: u64, share: u32, min_reserve_ns: u64) -> n_result;
    pub fn n_thread_stats(tid: crate::c_int, out: *mut kabi_thread_stats) -> n_result;
    pub fn thread_stack_bounds(low: *mut usize, high: *mut usize) -> n_result;
    pub fn wait_on_address(address: *mut u32, expected: u32, deadline: u64) -> n_result;
    pub fn wait_on_address64(address: *mut u64, expected: u64, deadline: u64) -> n_result;
    pub fn wake_address(address: *mut u32, count: crate::c_uint) -> n_result;
    pub fn n_yield();
    pub fn cpu_index() -> crate::c_uint;
    pub fn n_cpu_spin_hint();
    pub fn n_cpu_fence_all();
    pub fn n_cpu_fence_reads();
    pub fn n_cpu_fence_writes();
    pub fn n_power_request(cap: n_handle, action: u32) -> n_result;
    pub fn n_power_events(cap: n_handle, out: *mut kabi_power_events) -> n_result;
    pub fn n_power_events_watch(cap: n_handle) -> n_handle;
    pub fn n_power_windows(cap: n_handle, ask_to_close: bool, top_title: *mut crate::c_char, size: usize) -> n_result;
    pub fn n_power_say(cap: n_handle, state: *const kabi_power_state) -> n_result;
    pub fn n_power_windows_watch(cap: n_handle) -> n_handle;
    pub fn n_power_windows_watch_take(watch: n_handle) -> n_result;
    pub fn n_hal_list(since: u64, out: *mut crate::c_void, bytes: usize) -> n_result;
    pub fn n_hal_watch() -> n_handle;
    pub fn n_hal_ledger_update(ledger: *mut n_hal_ledger) -> n_result;
    pub fn n_hal_ledger_index(ledger: *const n_hal_ledger, id: u32) -> u32;
    pub fn n_hal_ledger_find(ledger: *const n_hal_ledger, id: u32) -> *const kabi_hal_device;
    pub fn n_hal_ledger_free(ledger: *mut n_hal_ledger);
    pub fn n_device_open(device: u32, name: *const crate::c_char, cap: n_handle) -> n_handle;
    pub fn n_device_request(opened: n_handle, call: *mut kabi_device_call) -> n_result;
    pub fn n_device_map(opened: n_handle, region: u32) -> n_handle;
    pub fn run_wait(path: *const crate::c_char, argv: *const *mut crate::c_char, end: *mut kabi_app_end) -> n_result;
    pub fn find_program(name: *const crate::c_char, out: *mut crate::c_char, n: usize) -> bool;
    pub fn n_nos_open(path: *const crate::c_char, out: *mut n_nos_document) -> n_result;
    pub fn n_nos_close(d: *mut n_nos_document);
    pub fn n_line_read(prompt: *const crate::c_char, buf: *mut crate::c_char, size: usize, flags: crate::c_int, complete: ::core::option::Option<n_line_complete>) -> crate::c_int;
    pub fn n_line_history(i: usize) -> *const crate::c_char;
    pub fn n_net_ip_parse(text: *const crate::c_char, ip: *mut kabi_net_ip) -> bool;
    pub fn n_net_ip_format(ip: *const kabi_net_ip, out: *mut crate::c_char, cap: usize) -> usize;
    pub fn n_net_endpoint_parse(text: *const crate::c_char, default_port: u16, ep: *mut kabi_net_endpoint) -> bool;
    pub fn n_net_endpoint_format(ep: *const kabi_net_endpoint, out: *mut crate::c_char, cap: usize) -> usize;
    pub fn n_net_host_literal(host: *const crate::c_char, ip: *mut kabi_net_ip) -> bool;
    pub fn n_net_ip_equal(a: *const kabi_net_ip, b: *const kabi_net_ip) -> bool;
    pub fn n_net_ip_is_unspecified(ip: *const kabi_net_ip) -> bool;
    pub fn n_net_ip_is_loopback(ip: *const kabi_net_ip) -> bool;
    pub fn n_net_ip_is_multicast(ip: *const kabi_net_ip) -> bool;
    pub fn n_net_ip_is_link_local(ip: *const kabi_net_ip) -> bool;
    pub fn n_net_sort_destinations(list: *mut kabi_net_ip, count: usize);
    pub fn n_net_adapters(out: *mut kabi_net_adapter, max: usize) -> n_result;
    pub fn n_net_stats(adapter: u32, out: *mut kabi_net_stats) -> n_result;
    pub fn n_net_addresses(out: *mut kabi_net_address, max: usize) -> n_result;
    pub fn n_net_routes(out: *mut kabi_net_route, max: usize) -> n_result;
    pub fn n_net_neighbors(out: *mut kabi_net_neighbor, max: usize) -> n_result;
    pub fn n_net_dns_servers(out: *mut kabi_net_dns, max: usize) -> n_result;
    pub fn n_net_watch() -> n_handle;
    pub fn n_net_source(destination: *const kabi_net_ip, source: *mut kabi_net_ip, adapter: *mut u32, flags: u32) -> n_result;
    pub fn n_net_address_add(cap: n_handle, address: *const kabi_net_address) -> n_result;
    pub fn n_net_address_remove(cap: n_handle, adapter: u32, ip: *const kabi_net_ip) -> n_result;
    pub fn n_net_route_add(cap: n_handle, route: *const kabi_net_route) -> n_result;
    pub fn n_net_route_remove(cap: n_handle, route: *const kabi_net_route) -> n_result;
    pub fn n_net_dns_set(cap: n_handle, adapter: u32, origin: u8, list: *const kabi_net_dns, count: usize) -> n_result;
    pub fn n_net_adapter_config(cap: n_handle, adapter: u32, config: *const kabi_net_adapter_config) -> n_result;
    pub fn n_net_stable_secret(cap: n_handle, secret: *const crate::c_void, bytes: usize) -> n_result;
    pub fn net_wait_up(deadline: u64) -> bool;
    pub fn n_net_wait(h: n_handle, events: u32, deadline: u64, cancel: n_handle) -> n_result;
    pub fn udp_open(local: *const kabi_net_endpoint) -> n_handle;
    pub fn udp_open_on(cap: n_handle, adapter: u32, local: *const kabi_net_endpoint) -> n_handle;
    pub fn udp_open_group(local: *const kabi_net_endpoint, member: n_handle, cpu: u32) -> n_handle;
    pub fn udp_send_to(s: n_handle, to: *const kabi_net_endpoint, buf: *const crate::c_void, len: usize) -> n_result;
    pub fn udp_receive_from(s: n_handle, buf: *mut crate::c_void, capacity: usize, info: *mut kabi_net_received) -> n_result;
    pub fn udp_receive(s: n_handle, buf: *mut crate::c_void, capacity: usize, info: *mut kabi_net_received, deadline: u64, cancel: n_handle) -> n_result;
    pub fn udp_join(s: n_handle, group: *const kabi_net_ip, adapter: u32, enter: bool) -> n_result;
    pub fn tcp_connect_start(remote: *const kabi_net_endpoint, local: *const kabi_net_endpoint) -> n_handle;
    pub fn tcp_result(s: n_handle) -> n_result;
    pub fn tcp_connect(remote: *const kabi_net_endpoint, deadline: u64, cancel: n_handle) -> n_handle;
    pub fn n_net_connect(host: *const crate::c_char, port: u16, deadline: u64, cancel: n_handle, info: *mut n_net_connect_info) -> n_handle;
    pub fn tcp_listen(local: *const kabi_net_endpoint, backlog: crate::c_int) -> n_handle;
    pub fn tcp_accept(listener: n_handle, remote: *mut kabi_net_endpoint, deadline: u64) -> n_handle;
    pub fn tcp_status(s: n_handle, out: *mut kabi_net_tcp_status) -> n_result;
    pub fn tcp_options(s: n_handle, set: *const kabi_net_tcp_options, was: *mut kabi_net_tcp_options) -> n_result;
    pub fn tcp_finish(s: n_handle) -> n_result;
    pub fn tcp_cancel(s: n_handle) -> n_result;
    pub fn tcp_recv(s: n_handle, buf: *mut crate::c_void, len: usize, deadline: u64) -> n_result;
    pub fn tcp_recv_cancellable(s: n_handle, buf: *mut crate::c_void, len: usize, deadline: u64, cancel: n_handle) -> n_result;
    pub fn tcp_send_until(s: n_handle, buf: *const crate::c_void, len: usize, deadline: u64) -> n_result;
    pub fn tcp_send_cancellable(s: n_handle, buf: *const crate::c_void, len: usize, deadline: u64, cancel: n_handle) -> n_result;
    pub fn tcp_send_some(s: n_handle, buf: *const crate::c_void, len: usize) -> n_result;
    pub fn n_net_endpoints(s: n_handle, local: *mut kabi_net_endpoint, remote: *mut kabi_net_endpoint) -> n_result;
    pub fn n_net_ring_map(s: n_handle, bytes: u64, view: *mut n_net_ring_view) -> n_result;
    pub fn n_net_ring_consumed(s: n_handle, view: *mut n_net_ring_view, position: u64, deadline: u64, cancel: n_handle) -> n_result;
    pub fn n_net_ring_unmap(view: *mut n_net_ring_view) -> n_result;
    pub fn echo_open(family: u32) -> n_handle;
    pub fn echo_send(s: n_handle, request: *const kabi_net_echo) -> n_result;
    pub fn echo_receive(s: n_handle, out: *mut kabi_net_echo) -> n_result;
    pub fn net_ping(peer: *const kabi_net_ip, sequence: u16, hop_limit: u8, deadline: u64, cancel: n_handle) -> n_result;
    pub fn l2_open(cap: n_handle, adapter: u32, ethertype: u16) -> n_handle;
    pub fn l2_send(s: n_handle, peer: *const u8, buf: *const crate::c_void, len: usize) -> n_result;
    pub fn l2_receive_from(s: n_handle, buf: *mut crate::c_void, capacity: usize, info: *mut kabi_net_l2_frame) -> n_result;
    pub fn l2_receive(s: n_handle, buf: *mut crate::c_void, capacity: usize, info: *mut kabi_net_l2_frame, deadline: u64, cancel: n_handle) -> n_result;
    pub fn l2_join(s: n_handle, mac: *const u8, enter: bool) -> n_result;
    pub fn gui_available() -> bool;
    pub fn n_compositor_running() -> bool;
    pub fn n_compositor_wait_ready(deadline: u64) -> n_result;
    pub fn screen_size(w: *mut crate::c_int, h: *mut crate::c_int) -> n_result;
    pub fn win_open(w: crate::c_int, h: crate::c_int, title: *const crate::c_char, flags: crate::c_int, out: *mut *mut window_t) -> n_result;
    pub fn win_close(win: *mut window_t);
    pub fn win_update(win: *mut window_t) -> n_result;
    pub fn win_update_rect(win: *mut window_t, x: crate::c_int, y: crate::c_int, w: crate::c_int, h: crate::c_int) -> n_result;
    pub fn win_begin_frame(win: *mut window_t) -> n_result;
    pub fn n_win_info(window: n_handle, out: *mut kabi_win_info) -> n_result;
    pub fn n_win_id(win: *mut window_t) -> u32;
    pub fn n_win_surface_set(window: n_handle, index: crate::c_uint, surface: *const kabi_win_surface) -> n_result;
    pub fn n_win_acquire(window: n_handle, deadline: u64) -> n_result;
    pub fn n_win_submit(window: n_handle, index: crate::c_uint, fence: n_handle, value: u64, flags: u32) -> n_result;
    pub fn n_win_frame_rate(window: n_handle, frame_rate_mhz: u32) -> n_result;
    pub fn win_resize(win: *mut window_t, w: crate::c_int, h: crate::c_int) -> n_result;
    pub fn win_set_title(win: *mut window_t, title: *const crate::c_char) -> n_result;
    pub fn win_move(win: *mut window_t, x: crate::c_int, y: crate::c_int) -> n_result;
    pub fn win_state(win: *mut window_t) -> n_result;
    pub fn win_fullscreen(win: *mut window_t, enabled: bool) -> n_result;
    pub fn win_direct(win: *mut window_t, wanted: bool) -> n_result;
    pub fn win_frame(win: *mut window_t) -> n_result;
    pub fn win_frame_rate(win: *mut window_t, frame_rate_mhz: u32) -> n_result;
    pub fn win_pointer(win: *mut window_t, pointer: *const kabi_win_pointer) -> n_result;
    pub fn win_pointer_shape(win: *mut window_t, shape: u32) -> n_result;
    pub fn win_pointer_lock(win: *mut window_t, locked: bool) -> n_result;
    pub fn n_input_devices(out: *mut *mut n_input_device) -> n_result;
    pub fn n_input_device_find(device: u32, out: *mut n_input_device) -> n_result;
    pub fn win_event(win: *mut window_t, e: *mut kabi_gui_event, deadline: u64) -> n_result;
    pub fn n_key_translate(e: *mut kabi_gui_event);
    pub fn n_key_vt_bytes(key: u32, mods: u32, out: *mut crate::c_char) -> usize;
    pub fn n_console_receive(h: n_handle, buf: *mut crate::c_void, cap: usize, flags: u32) -> n_result;
    pub fn clipboard_set(s: *const crate::c_char, n: usize) -> n_result;
    pub fn clipboard_get(buf: *mut crate::c_char, n: usize) -> n_result;
    pub fn gui_launch(path: *const crate::c_char, arg: *const crate::c_char) -> n_result;
    pub fn sound_effect(hz: crate::c_int, hz2: crate::c_int, ms: crate::c_int, wave: crate::c_int) -> bool;
    pub fn wav_open(w: *mut wav, path: *const crate::c_char) -> wav_problem;
    pub fn wav_close(w: *mut wav);
    pub fn wav_seek(w: *mut wav, frame: u32);
    pub fn wav_read(w: *mut wav, out: *mut i16, frames: crate::c_int) -> crate::c_int;
    pub fn wav_ms(w: *const wav, frame: u32) -> u32;
    pub fn n_store_private_open(cap: n_handle, region: u32, user: u32, access: crate::c_int) -> n_handle;
    pub fn n_service_ready() -> n_result;
    pub fn n_service_session(kind: u32, user: u32, session: u32) -> n_result;
    pub fn n_accounts_call(request: *const kabi_accounts_request, reply: *mut kabi_accounts_reply) -> n_result;
    pub fn n_accounts_list(out: *mut *mut kabi_account) -> n_result;
    pub fn n_services_list(out: *mut *mut kabi_service_status) -> n_result;
    pub fn n_services_control(op: u32, name: *const crate::c_char, argument: *const crate::c_char) -> n_result;
    pub fn n_session_end() -> n_result;
    pub fn n_session_stop(cap: n_handle, session: u32) -> n_result;
    pub fn n_document_ask_open(start: *const crate::c_char, out: *mut crate::c_char, n: usize) -> n_result;
    pub fn n_document_ask_save(start: *const crate::c_char, out: *mut crate::c_char, n: usize) -> n_result;
    pub fn n_document_ask_folder(start: *const crate::c_char, out: *mut crate::c_char, n: usize) -> n_result;
    pub fn n_document_ask_open_many(start: *const crate::c_char, out: *mut *mut crate::c_char) -> n_result;
    pub fn n_programs_list(out: *mut *mut n_program) -> n_result;
    pub fn n_programs_claims(out: *mut *mut n_program_claim) -> n_result;
    pub fn n_program_by_number(number: u64, language: u32, out: *mut *mut n_program) -> n_result;
    pub fn n_program_place(id: u32, flags: u32) -> n_result;
    pub fn n_program_run(p: *const n_program, document: *const crate::c_char) -> n_result;
    pub fn n_program_open_document(path: *const crate::c_char) -> n_result;
    pub fn n_program_choose(id: u32, type_: *const crate::c_char) -> n_result;
    pub fn n_program_commands(name: *const crate::c_char, out: *mut *mut n_program_command) -> n_result;
    pub fn n_machine_power(op: u32) -> n_result;
    pub fn n_machine_choose(op: u32) -> n_result;
    pub fn n_machine_screen(screen: u32, pixels: *mut *mut u32, width: *mut crate::c_int, height: *mut crate::c_int) -> n_result;
    pub fn net_resolve(name: *const crate::c_char, families: u32, out: *mut kabi_net_ip, capacity: usize, result: *mut kabi_dns_result, resolver: *const kabi_net_endpoint, cancel: n_handle) -> n_result;
    pub fn n_net_lookup_start(name: *const crate::c_char, families: u32, resolver: *const kabi_net_endpoint) -> *mut n_net_lookup;
    pub fn n_net_lookup_handle(lookup: *const n_net_lookup) -> n_handle;
    pub fn n_net_lookup_take(lookup: *mut n_net_lookup, out: *mut n_net_answer) -> n_result;
    pub fn n_net_lookup_free(lookup: *mut n_net_lookup);
    pub fn net_proxy_for(host: *const crate::c_char, proxy: *mut crate::c_char, cap: usize, port: *mut u16) -> bool;
    pub fn n_network_links(out: *mut *mut kabi_network_link) -> n_result;
    pub fn n_clock_wall_step(cap: n_handle, unix_ns: i64) -> n_result;
    pub fn n_clock_wall_slew(cap: n_handle, offset_ns: i64, ppm: u32) -> n_result;
    pub fn n_rtc_zone(cap: n_handle, zone: i32) -> n_result;
    pub fn n_rtc_read(cap: n_handle, local_ns: *mut i64) -> n_result;
    pub fn n_rtc_write(cap: n_handle, zone: i32) -> n_result;
    pub fn n_setting_device(text: *const crate::c_char) -> u64;
    pub fn n_setting_get(id: kabi_setting_id, out: *mut crate::c_void, cap: usize) -> n_result;
    pub fn n_setting_get_int(id: kabi_setting_id, out: *mut i32) -> n_result;
    pub fn n_setting_set(id: kabi_setting_id, value: *const crate::c_void, length: usize, reason: *mut u32) -> n_result;
    pub fn n_setting_set_int(id: kabi_setting_id, value: i32, reason: *mut u32) -> n_result;
    pub fn n_setting_set_if(id: kabi_setting_id, expected: *const crate::c_void, expected_length: usize, value: *const crate::c_void, length: usize, reason: *mut u32) -> n_result;
    pub fn n_setting_try(id: kabi_setting_id, value: *const crate::c_void, length: usize, revert_to: *const crate::c_void, revert_length: usize, trial_ms: u32, reason: *mut u32) -> n_result;
    pub fn n_setting_preview(id: kabi_setting_id, value: *const crate::c_void, length: usize, reason: *mut u32) -> n_result;
    pub fn n_setting_commit(id: kabi_setting_id, reason: *mut u32) -> n_result;
    pub fn n_setting_revert(id: kabi_setting_id, reason: *mut u32) -> n_result;
    pub fn n_setting_watch(domain: u32, key: u32, out: *mut n_setting_watch) -> n_result;
    pub fn n_setting_watch_take(watch: n_handle, out: *mut kabi_settings_changed) -> n_result;
    pub fn n_setting_watch_close(watch: *mut n_setting_watch);
    pub fn n_setting_list(out: *mut *mut kabi_setting_decl) -> n_result;
    pub fn n_setting_declare(declarations: *const kabi_setting_decl, count: usize, reason: *mut u32) -> n_result;
    pub fn n_setting_owner_open(declarations: *const kabi_setting_decl, count: usize) -> n_handle;
    pub fn n_setting_owner_declare(owner: n_handle, declarations: *const kabi_setting_decl, count: usize) -> n_result;
    pub fn n_setting_owner_take(owner: n_handle, id: *mut kabi_setting_id, value: *mut crate::c_void, cap: usize, length: *mut u32, serial: *mut u32) -> n_result;
    pub fn n_setting_owner_answer(owner: n_handle, serial: u32, result: n_result) -> n_result;
    pub fn n_machine_name(out: *mut crate::c_char, cap: usize) -> n_result;
    pub fn n_setting_session(user: u32) -> n_result;
    pub fn timespec_get(ts: *mut timespec, base: crate::c_int) -> crate::c_int;
    pub fn timespec_getres(ts: *mut timespec, base: crate::c_int) -> crate::c_int;
    pub fn time(t: *mut time_t) -> time_t;
    pub fn clock() -> clock_t;
    pub fn localtime(t: *const time_t) -> *mut tm;
    pub fn gmtime(t: *const time_t) -> *mut tm;
    pub fn localtime_r(t: *const time_t, result: *mut tm) -> *mut tm;
    pub fn gmtime_r(t: *const time_t, result: *mut tm) -> *mut tm;
    pub fn strftime(s: *mut crate::c_char, max: usize, fmt: *const crate::c_char, tm: *const tm) -> usize;
    pub fn mktime(tm: *mut tm) -> time_t;
    pub fn timegm(tm: *mut tm) -> time_t;
    pub fn difftime(t1: time_t, t0: time_t) -> f64;
    pub fn asctime(tm: *const tm) -> *mut crate::c_char;
    pub fn ctime(t: *const time_t) -> *mut crate::c_char;
    pub fn n_locale_now(out: *mut n_locale);
    pub fn n_language_now() -> u32;
    pub fn n_language_changed(seen: *mut u64) -> bool;
    pub fn n_language_watch() -> n_handle;
    pub fn n_locale_long_date(out: *mut crate::c_char, cap: usize, tm: *const tm) -> usize;
    pub fn n_locale_languages(out: *mut crate::c_char, cap: usize) -> usize;
    pub fn n_locale_intl() -> *const crate::c_char;
    pub fn n_locale_date(out: *mut crate::c_char, cap: usize, tm: *const tm) -> usize;
    pub fn n_locale_time(out: *mut crate::c_char, cap: usize, tm: *const tm, seconds: bool) -> usize;
    pub fn n_locale_day(out: *mut crate::c_char, cap: usize, tm: *const tm) -> usize;
    pub fn n_locale_number(out: *mut crate::c_char, cap: usize, value: crate::c_longlong) -> usize;
    pub fn n_locale_result(r: n_result) -> *const crate::c_char;
    pub fn n_locale_link_failure(out: *mut crate::c_char, cap: usize, failure: *const kabi_link_failure) -> usize;
    pub fn n_locale_weekday(index: crate::c_int, abbreviated: bool) -> *const crate::c_char;
    pub fn n_locale_month(index: crate::c_int, abbreviated: bool) -> *const crate::c_char;
    pub fn call_once(flag: *mut once_flag, func: ::core::option::Option<unsafe extern "C" fn()>);
    pub fn malloc(n: usize) -> *mut crate::c_void;
    pub fn calloc(n: usize, m: usize) -> *mut crate::c_void;
    pub fn realloc(p: *mut crate::c_void, n: usize) -> *mut crate::c_void;
    pub fn free(p: *mut crate::c_void);
    pub fn aligned_alloc(alignment: usize, n: usize) -> *mut crate::c_void;
    pub fn free_sized(p: *mut crate::c_void, size: usize);
    pub fn free_aligned_sized(p: *mut crate::c_void, alignment: usize, size: usize);
    pub fn memalignment(p: *const crate::c_void) -> usize;
    pub fn exit(code: crate::c_int) -> !;
    pub fn _Exit(code: crate::c_int) -> !;
    pub fn abort() -> !;
    pub fn atexit(fn_: ::core::option::Option<unsafe extern "C" fn()>) -> crate::c_int;
    pub fn quick_exit(code: crate::c_int) -> !;
    pub fn at_quick_exit(fn_: ::core::option::Option<unsafe extern "C" fn()>) -> crate::c_int;
    pub fn atoi(s: *const crate::c_char) -> crate::c_int;
    pub fn atol(s: *const crate::c_char) -> crate::c_long;
    pub fn atof(s: *const crate::c_char) -> f64;
    pub fn strtol(s: *const crate::c_char, end: *mut *mut crate::c_char, base: crate::c_int) -> crate::c_long;
    pub fn strtoul(s: *const crate::c_char, end: *mut *mut crate::c_char, base: crate::c_int) -> crate::c_ulong;
    pub fn strtoll(s: *const crate::c_char, end: *mut *mut crate::c_char, base: crate::c_int) -> crate::c_longlong;
    pub fn strtoull(s: *const crate::c_char, end: *mut *mut crate::c_char, base: crate::c_int) -> crate::c_ulonglong;
    pub fn strtod(s: *const crate::c_char, end: *mut *mut crate::c_char) -> f64;
    pub fn strfromd(s: *mut crate::c_char, n: usize, format: *const crate::c_char, fp: f64) -> crate::c_int;
    pub fn strfromf(s: *mut crate::c_char, n: usize, format: *const crate::c_char, fp: f32) -> crate::c_int;
    pub fn abs(x: crate::c_int) -> crate::c_int;
    pub fn labs(x: crate::c_long) -> crate::c_long;
    pub fn rand() -> crate::c_int;
    pub fn srand(seed: crate::c_uint);
    pub fn qsort(base: *mut crate::c_void, n: usize, size: usize, cmp: ::core::option::Option<unsafe extern "C" fn(*const crate::c_void, *const crate::c_void) -> crate::c_int>);
    pub fn qsort_s(base: *mut crate::c_void, n: usize, size: usize, cmp: ::core::option::Option<unsafe extern "C" fn(*const crate::c_void, *const crate::c_void, *mut crate::c_void) -> crate::c_int>, context: *mut crate::c_void) -> crate::c_int;
    pub fn getenv(name: *const crate::c_char) -> *mut crate::c_char;
    pub fn system(cmd: *const crate::c_char) -> crate::c_int;
    pub fn strtof(s: *const crate::c_char, end: *mut *mut crate::c_char) -> f32;
    pub fn atoll(s: *const crate::c_char) -> crate::c_longlong;
    pub fn llabs(x: crate::c_longlong) -> crate::c_longlong;
    pub fn div(a: crate::c_int, b: crate::c_int) -> div_t;
    pub fn ldiv(a: crate::c_long, b: crate::c_long) -> ldiv_t;
    pub fn lldiv(a: crate::c_longlong, b: crate::c_longlong) -> lldiv_t;
    pub fn bsearch(key: *const crate::c_void, base: *const crate::c_void, n: usize, size: usize, cmp: ::core::option::Option<unsafe extern "C" fn(*const crate::c_void, *const crate::c_void) -> crate::c_int>) -> *mut crate::c_void;
    pub fn mblen(s: *const crate::c_char, n: usize) -> crate::c_int;
    pub fn mbtowc(pwc: *mut wchar_t, s: *const crate::c_char, n: usize) -> crate::c_int;
    pub fn wctomb(s: *mut crate::c_char, wc: wchar_t) -> crate::c_int;
    pub fn mbstowcs(dst: *mut wchar_t, src: *const crate::c_char, n: usize) -> usize;
    pub fn wcstombs(dst: *mut crate::c_char, src: *const wchar_t, n: usize) -> usize;
    pub fn memcpy(dst: *mut crate::c_void, src: *const crate::c_void, n: usize) -> *mut crate::c_void;
    pub fn memccpy(dst: *mut crate::c_void, src: *const crate::c_void, c: crate::c_int, n: usize) -> *mut crate::c_void;
    pub fn memmove(dst: *mut crate::c_void, src: *const crate::c_void, n: usize) -> *mut crate::c_void;
    pub fn memset(dst: *mut crate::c_void, c: crate::c_int, n: usize) -> *mut crate::c_void;
    pub fn memset_explicit(dst: *mut crate::c_void, c: crate::c_int, n: usize) -> *mut crate::c_void;
    pub fn memcmp(a: *const crate::c_void, b: *const crate::c_void, n: usize) -> crate::c_int;
    pub fn memchr(s: *const crate::c_void, c: crate::c_int, n: usize) -> *mut crate::c_void;
    pub fn strlen(s: *const crate::c_char) -> usize;
    pub fn strcpy(d: *mut crate::c_char, s: *const crate::c_char) -> *mut crate::c_char;
    pub fn strncpy(d: *mut crate::c_char, s: *const crate::c_char, n: usize) -> *mut crate::c_char;
    pub fn strcat(d: *mut crate::c_char, s: *const crate::c_char) -> *mut crate::c_char;
    pub fn strncat(d: *mut crate::c_char, s: *const crate::c_char, n: usize) -> *mut crate::c_char;
    pub fn strcmp(a: *const crate::c_char, b: *const crate::c_char) -> crate::c_int;
    pub fn strncmp(a: *const crate::c_char, b: *const crate::c_char, n: usize) -> crate::c_int;
    pub fn strcoll(a: *const crate::c_char, b: *const crate::c_char) -> crate::c_int;
    pub fn strxfrm(d: *mut crate::c_char, s: *const crate::c_char, n: usize) -> usize;
    pub fn strchr(s: *const crate::c_char, c: crate::c_int) -> *mut crate::c_char;
    pub fn strrchr(s: *const crate::c_char, c: crate::c_int) -> *mut crate::c_char;
    pub fn strstr(h: *const crate::c_char, n: *const crate::c_char) -> *mut crate::c_char;
    pub fn strdup(s: *const crate::c_char) -> *mut crate::c_char;
    pub fn strndup(s: *const crate::c_char, n: usize) -> *mut crate::c_char;
    pub fn strtok(s: *mut crate::c_char, delim: *const crate::c_char) -> *mut crate::c_char;
    pub fn strspn(s: *const crate::c_char, accept: *const crate::c_char) -> usize;
    pub fn strcspn(s: *const crate::c_char, reject: *const crate::c_char) -> usize;
    pub fn strpbrk(s: *const crate::c_char, accept: *const crate::c_char) -> *mut crate::c_char;
    pub fn strerror(e: crate::c_int) -> *mut crate::c_char;
    pub fn thrd_create(thr: *mut thrd_t, func: thrd_start_t, arg: *mut crate::c_void) -> crate::c_int;
    pub fn thrd_current() -> thrd_t;
    pub fn thrd_detach(thr: thrd_t) -> crate::c_int;
    pub fn thrd_equal(a: thrd_t, b: thrd_t) -> crate::c_int;
    pub fn thrd_exit(res: crate::c_int) -> !;
    pub fn thrd_join(thr: thrd_t, res: *mut crate::c_int) -> crate::c_int;
    pub fn thrd_sleep(duration: *const timespec, remaining: *mut timespec) -> crate::c_int;
    pub fn thrd_yield();
    pub fn mtx_init(mtx: *mut mtx_t, type_: crate::c_int) -> crate::c_int;
    pub fn mtx_destroy(mtx: *mut mtx_t);
    pub fn mtx_lock(mtx: *mut mtx_t) -> crate::c_int;
    pub fn mtx_timedlock(mtx: *mut mtx_t, ts: *const timespec) -> crate::c_int;
    pub fn mtx_trylock(mtx: *mut mtx_t) -> crate::c_int;
    pub fn mtx_unlock(mtx: *mut mtx_t) -> crate::c_int;
    pub fn cnd_init(cond: *mut cnd_t) -> crate::c_int;
    pub fn cnd_destroy(cond: *mut cnd_t);
    pub fn cnd_signal(cond: *mut cnd_t) -> crate::c_int;
    pub fn cnd_broadcast(cond: *mut cnd_t) -> crate::c_int;
    pub fn cnd_wait(cond: *mut cnd_t, mtx: *mut mtx_t) -> crate::c_int;
    pub fn cnd_timedwait(cond: *mut cnd_t, mtx: *mut mtx_t, ts: *const timespec) -> crate::c_int;
    pub fn tss_create(key: *mut tss_t, dtor: tss_dtor_t) -> crate::c_int;
    pub fn tss_delete(key: tss_t);
    pub fn tss_get(key: tss_t) -> *mut crate::c_void;
    pub fn tss_set(key: tss_t, value: *mut crate::c_void) -> crate::c_int;
    pub fn http_target_of(url: *const crate::c_char, t: *mut http_target) -> web_url_result;
    pub fn http_target_free(t: *mut http_target);
    pub fn http_request(rq: *const http_req, resp: *mut http_resp) -> crate::c_int;
    pub fn http_request_limited(rq: *const http_req, resp: *mut http_resp, body_limit: usize) -> crate::c_int;
    pub fn http_request_stream(arg0: *const http_req, arg1: *mut http_resp, arg2: usize, arg3: *const http_stream_hooks) -> crate::c_int;
    pub fn http_request_stream_timed(arg0: *const http_req, arg1: *mut http_resp, arg2: usize, arg3: *const http_stream_hooks, arg4: *mut http_transport_timing) -> crate::c_int;
    pub fn http_request_stream_ex(arg0: *const http_req, arg1: *mut http_resp, arg2: usize, arg3: *const http_stream_hooks, arg4: *mut http_transport_timing, partition: *const crate::c_char, arg6: *mut http_transport_result) -> crate::c_int;
    pub fn http_request_h2_prior_knowledge_ex(arg0: *const http_req, arg1: *mut http_resp, arg2: usize, arg3: *const http_stream_hooks, partition: *const crate::c_char, arg5: *mut http_transport_result) -> crate::c_int;
    pub fn http_pool_clear();
    pub fn http_resp_free(resp: *mut http_resp);
    pub fn http_response_headers(resp: *const http_resp) -> *const crate::c_char;
    pub fn http_response_status_text(resp: *const http_resp) -> *const crate::c_char;
    pub fn http_header(resp: *const http_resp, name: *const crate::c_char, out: *mut crate::c_char, n: usize) -> *mut crate::c_char;
    pub fn n_errno_slot() -> *mut crate::c_int;
    pub fn __assert_failed(expression: *const crate::c_char, file: *const crate::c_char, line: crate::c_int, function: *const crate::c_char) -> !;
    pub fn feclearexcept(excepts: crate::c_int) -> crate::c_int;
    pub fn fegetexceptflag(flag: *mut fexcept_t, excepts: crate::c_int) -> crate::c_int;
    pub fn feraiseexcept(excepts: crate::c_int) -> crate::c_int;
    pub fn fesetexceptflag(flag: *const fexcept_t, excepts: crate::c_int) -> crate::c_int;
    pub fn fesetexcept(excepts: crate::c_int) -> crate::c_int;
    pub fn fetestexcept(excepts: crate::c_int) -> crate::c_int;
    pub fn fetestexceptflag(flag: *const fexcept_t, excepts: crate::c_int) -> crate::c_int;
    pub fn fegetmode(mode: *mut femode_t) -> crate::c_int;
    pub fn fesetmode(mode: *const femode_t) -> crate::c_int;
    pub fn fegetround() -> crate::c_int;
    pub fn fesetround(round: crate::c_int) -> crate::c_int;
    pub fn fegetenv(env: *mut fenv_t) -> crate::c_int;
    pub fn feholdexcept(env: *mut fenv_t) -> crate::c_int;
    pub fn fesetenv(env: *const fenv_t) -> crate::c_int;
    pub fn feupdateenv(env: *const fenv_t) -> crate::c_int;
    pub fn imaxabs(j: intmax_t) -> intmax_t;
    pub fn imaxdiv(numer: intmax_t, denom: intmax_t) -> imaxdiv_t;
    pub fn strtoimax(s: *const crate::c_char, end: *mut *mut crate::c_char, base: crate::c_int) -> intmax_t;
    pub fn strtoumax(s: *const crate::c_char, end: *mut *mut crate::c_char, base: crate::c_int) -> uintmax_t;
    pub fn wcstoimax(s: *const __nocturne_wchar_t, end: *mut *mut __nocturne_wchar_t, base: crate::c_int) -> intmax_t;
    pub fn wcstoumax(s: *const __nocturne_wchar_t, end: *mut *mut __nocturne_wchar_t, base: crate::c_int) -> uintmax_t;
    pub fn setlocale(category: crate::c_int, locale: *const crate::c_char) -> *mut crate::c_char;
    pub fn localeconv() -> *mut lconv;
    pub fn sqrt(x: f64) -> f64;
    pub fn fabs(x: f64) -> f64;
    pub fn sin(x: f64) -> f64;
    pub fn cos(x: f64) -> f64;
    pub fn tan(x: f64) -> f64;
    pub fn atan(x: f64) -> f64;
    pub fn atan2(y: f64, x: f64) -> f64;
    pub fn asin(x: f64) -> f64;
    pub fn acos(x: f64) -> f64;
    pub fn exp(x: f64) -> f64;
    pub fn log(x: f64) -> f64;
    pub fn log10(x: f64) -> f64;
    pub fn log2(x: f64) -> f64;
    pub fn pow(x: f64, y: f64) -> f64;
    pub fn floor(x: f64) -> f64;
    pub fn ceil(x: f64) -> f64;
    pub fn round(x: f64) -> f64;
    pub fn trunc(x: f64) -> f64;
    pub fn fmod(x: f64, y: f64) -> f64;
    pub fn hypot(x: f64, y: f64) -> f64;
    pub fn sinh(x: f64) -> f64;
    pub fn cosh(x: f64) -> f64;
    pub fn tanh(x: f64) -> f64;
    pub fn erf(x: f64) -> f64;
    pub fn erfc(x: f64) -> f64;
    pub fn sqrtf(x: f32) -> f32;
    pub fn sinf(x: f32) -> f32;
    pub fn cosf(x: f32) -> f32;
    pub fn fabsf(x: f32) -> f32;
    pub fn floorf(x: f32) -> f32;
    pub fn hypotf(x: f32, y: f32) -> f32;
    pub fn sinhf(x: f32) -> f32;
    pub fn coshf(x: f32) -> f32;
    pub fn tanhf(x: f32) -> f32;
    pub fn asinhf(x: f32) -> f32;
    pub fn acoshf(x: f32) -> f32;
    pub fn atanhf(x: f32) -> f32;
    pub fn log10f(x: f32) -> f32;
    pub fn cbrtf(x: f32) -> f32;
    pub fn expm1f(x: f32) -> f32;
    pub fn log1pf(x: f32) -> f32;
    pub fn ldexp(x: f64, e: crate::c_int) -> f64;
    pub fn ldexpf(x: f32, e: crate::c_int) -> f32;
    pub fn scalbn(x: f64, e: crate::c_int) -> f64;
    pub fn frexp(x: f64, e: *mut crate::c_int) -> f64;
    pub fn ilogb(x: f64) -> crate::c_int;
    pub fn ilogbf(x: f32) -> crate::c_int;
    pub fn logb(x: f64) -> f64;
    pub fn logbf(x: f32) -> f32;
    pub fn modf(x: f64, ip: *mut f64) -> f64;
    pub fn copysign(x: f64, y: f64) -> f64;
    pub fn fmin(a: f64, b: f64) -> f64;
    pub fn fmax(a: f64, b: f64) -> f64;
    pub fn fminf(a: f32, b: f32) -> f32;
    pub fn fmaxf(a: f32, b: f32) -> f32;
    pub fn lround(x: f64) -> crate::c_long;
    pub fn exp2(x: f64) -> f64;
    pub fn cbrt(x: f64) -> f64;
    pub fn ceilf(x: f32) -> f32;
    pub fn roundf(x: f32) -> f32;
    pub fn truncf(x: f32) -> f32;
    pub fn powf(x: f32, y: f32) -> f32;
    pub fn expf(x: f32) -> f32;
    pub fn logf(x: f32) -> f32;
    pub fn tanf(x: f32) -> f32;
    pub fn atan2f(y: f32, x: f32) -> f32;
    pub fn acosf(x: f32) -> f32;
    pub fn asinf(x: f32) -> f32;
    pub fn atanf(x: f32) -> f32;
    pub fn fmodf(x: f32, y: f32) -> f32;
    pub fn lrint(x: f64) -> crate::c_long;
    pub fn lrintf(x: f32) -> crate::c_long;
    pub fn llrint(x: f64) -> crate::c_longlong;
    pub fn llrintf(x: f32) -> crate::c_longlong;
    pub fn rint(x: f64) -> f64;
    pub fn rintf(x: f32) -> f32;
    pub fn lroundf(x: f32) -> crate::c_long;
    pub fn llround(x: f64) -> crate::c_longlong;
    pub fn llroundf(x: f32) -> crate::c_longlong;
    pub fn roundeven(x: f64) -> f64;
    pub fn roundevenf(x: f32) -> f32;
    pub fn copysignf(x: f32, y: f32) -> f32;
    pub fn frexpf(x: f32, e: *mut crate::c_int) -> f32;
    pub fn log2f(x: f32) -> f32;
    pub fn exp2f(x: f32) -> f32;
    pub fn nan(tag: *const crate::c_char) -> f64;
    pub fn nanf(tag: *const crate::c_char) -> f32;
    pub fn nextafter(x: f64, y: f64) -> f64;
    pub fn nextafterf(x: f32, y: f32) -> f32;
    pub fn fma(x: f64, y: f64, z: f64) -> f64;
    pub fn fmaf(x: f32, y: f32, z: f32) -> f32;
    pub fn nearbyint(x: f64) -> f64;
    pub fn nearbyintf(x: f32) -> f32;
    pub fn expm1(x: f64) -> f64;
    pub fn log1p(x: f64) -> f64;
    pub fn acosh(x: f64) -> f64;
    pub fn asinh(x: f64) -> f64;
    pub fn atanh(x: f64) -> f64;
    pub fn setjmp(env: *mut crate::c_long) -> crate::c_int;
    pub fn longjmp(env: *mut crate::c_long, val: crate::c_int) -> !;
    pub fn signal(sig: crate::c_int, func: __n_signal_handler) -> __n_signal_handler;
    pub fn raise(sig: crate::c_int) -> crate::c_int;
    pub fn stdc_leading_zeros_uc(value: crate::c_uchar) -> crate::c_uint;
    pub fn stdc_leading_zeros_us(value: crate::c_ushort) -> crate::c_uint;
    pub fn stdc_leading_zeros_ui(value: crate::c_uint) -> crate::c_uint;
    pub fn stdc_leading_zeros_ul(value: crate::c_ulong) -> crate::c_uint;
    pub fn stdc_leading_zeros_ull(value: crate::c_ulonglong) -> crate::c_uint;
    pub fn stdc_leading_ones_uc(value: crate::c_uchar) -> crate::c_uint;
    pub fn stdc_leading_ones_us(value: crate::c_ushort) -> crate::c_uint;
    pub fn stdc_leading_ones_ui(value: crate::c_uint) -> crate::c_uint;
    pub fn stdc_leading_ones_ul(value: crate::c_ulong) -> crate::c_uint;
    pub fn stdc_leading_ones_ull(value: crate::c_ulonglong) -> crate::c_uint;
    pub fn stdc_trailing_zeros_uc(value: crate::c_uchar) -> crate::c_uint;
    pub fn stdc_trailing_zeros_us(value: crate::c_ushort) -> crate::c_uint;
    pub fn stdc_trailing_zeros_ui(value: crate::c_uint) -> crate::c_uint;
    pub fn stdc_trailing_zeros_ul(value: crate::c_ulong) -> crate::c_uint;
    pub fn stdc_trailing_zeros_ull(value: crate::c_ulonglong) -> crate::c_uint;
    pub fn stdc_trailing_ones_uc(value: crate::c_uchar) -> crate::c_uint;
    pub fn stdc_trailing_ones_us(value: crate::c_ushort) -> crate::c_uint;
    pub fn stdc_trailing_ones_ui(value: crate::c_uint) -> crate::c_uint;
    pub fn stdc_trailing_ones_ul(value: crate::c_ulong) -> crate::c_uint;
    pub fn stdc_trailing_ones_ull(value: crate::c_ulonglong) -> crate::c_uint;
    pub fn stdc_first_leading_zero_uc(value: crate::c_uchar) -> crate::c_uint;
    pub fn stdc_first_leading_zero_us(value: crate::c_ushort) -> crate::c_uint;
    pub fn stdc_first_leading_zero_ui(value: crate::c_uint) -> crate::c_uint;
    pub fn stdc_first_leading_zero_ul(value: crate::c_ulong) -> crate::c_uint;
    pub fn stdc_first_leading_zero_ull(value: crate::c_ulonglong) -> crate::c_uint;
    pub fn stdc_first_leading_one_uc(value: crate::c_uchar) -> crate::c_uint;
    pub fn stdc_first_leading_one_us(value: crate::c_ushort) -> crate::c_uint;
    pub fn stdc_first_leading_one_ui(value: crate::c_uint) -> crate::c_uint;
    pub fn stdc_first_leading_one_ul(value: crate::c_ulong) -> crate::c_uint;
    pub fn stdc_first_leading_one_ull(value: crate::c_ulonglong) -> crate::c_uint;
    pub fn stdc_first_trailing_zero_uc(value: crate::c_uchar) -> crate::c_uint;
    pub fn stdc_first_trailing_zero_us(value: crate::c_ushort) -> crate::c_uint;
    pub fn stdc_first_trailing_zero_ui(value: crate::c_uint) -> crate::c_uint;
    pub fn stdc_first_trailing_zero_ul(value: crate::c_ulong) -> crate::c_uint;
    pub fn stdc_first_trailing_zero_ull(value: crate::c_ulonglong) -> crate::c_uint;
    pub fn stdc_first_trailing_one_uc(value: crate::c_uchar) -> crate::c_uint;
    pub fn stdc_first_trailing_one_us(value: crate::c_ushort) -> crate::c_uint;
    pub fn stdc_first_trailing_one_ui(value: crate::c_uint) -> crate::c_uint;
    pub fn stdc_first_trailing_one_ul(value: crate::c_ulong) -> crate::c_uint;
    pub fn stdc_first_trailing_one_ull(value: crate::c_ulonglong) -> crate::c_uint;
    pub fn stdc_count_zeros_uc(value: crate::c_uchar) -> crate::c_uint;
    pub fn stdc_count_zeros_us(value: crate::c_ushort) -> crate::c_uint;
    pub fn stdc_count_zeros_ui(value: crate::c_uint) -> crate::c_uint;
    pub fn stdc_count_zeros_ul(value: crate::c_ulong) -> crate::c_uint;
    pub fn stdc_count_zeros_ull(value: crate::c_ulonglong) -> crate::c_uint;
    pub fn stdc_count_ones_uc(value: crate::c_uchar) -> crate::c_uint;
    pub fn stdc_count_ones_us(value: crate::c_ushort) -> crate::c_uint;
    pub fn stdc_count_ones_ui(value: crate::c_uint) -> crate::c_uint;
    pub fn stdc_count_ones_ul(value: crate::c_ulong) -> crate::c_uint;
    pub fn stdc_count_ones_ull(value: crate::c_ulonglong) -> crate::c_uint;
    pub fn stdc_bit_width_uc(value: crate::c_uchar) -> crate::c_uint;
    pub fn stdc_bit_width_us(value: crate::c_ushort) -> crate::c_uint;
    pub fn stdc_bit_width_ui(value: crate::c_uint) -> crate::c_uint;
    pub fn stdc_bit_width_ul(value: crate::c_ulong) -> crate::c_uint;
    pub fn stdc_bit_width_ull(value: crate::c_ulonglong) -> crate::c_uint;
    pub fn stdc_has_single_bit_uc(value: crate::c_uchar) -> bool;
    pub fn stdc_has_single_bit_us(value: crate::c_ushort) -> bool;
    pub fn stdc_has_single_bit_ui(value: crate::c_uint) -> bool;
    pub fn stdc_has_single_bit_ul(value: crate::c_ulong) -> bool;
    pub fn stdc_has_single_bit_ull(value: crate::c_ulonglong) -> bool;
    pub fn stdc_bit_floor_uc(value: crate::c_uchar) -> crate::c_uchar;
    pub fn stdc_bit_floor_us(value: crate::c_ushort) -> crate::c_ushort;
    pub fn stdc_bit_floor_ui(value: crate::c_uint) -> crate::c_uint;
    pub fn stdc_bit_floor_ul(value: crate::c_ulong) -> crate::c_ulong;
    pub fn stdc_bit_floor_ull(value: crate::c_ulonglong) -> crate::c_ulonglong;
    pub fn stdc_bit_ceil_uc(value: crate::c_uchar) -> crate::c_uchar;
    pub fn stdc_bit_ceil_us(value: crate::c_ushort) -> crate::c_ushort;
    pub fn stdc_bit_ceil_ui(value: crate::c_uint) -> crate::c_uint;
    pub fn stdc_bit_ceil_ul(value: crate::c_ulong) -> crate::c_ulong;
    pub fn stdc_bit_ceil_ull(value: crate::c_ulonglong) -> crate::c_ulonglong;
    pub static mut stdin: *mut FILE;
    pub static mut stdout: *mut FILE;
    pub static mut stderr: *mut FILE;
    pub fn fopen(path: *const crate::c_char, mode: *const crate::c_char) -> *mut FILE;
    pub fn freopen(path: *const crate::c_char, mode: *const crate::c_char, f: *mut FILE) -> *mut FILE;
    pub fn fclose(f: *mut FILE) -> crate::c_int;
    pub fn fread(buf: *mut crate::c_void, size: usize, n: usize, f: *mut FILE) -> usize;
    pub fn fwrite(buf: *const crate::c_void, size: usize, n: usize, f: *mut FILE) -> usize;
    pub fn fgetc(f: *mut FILE) -> crate::c_int;
    pub fn getc(f: *mut FILE) -> crate::c_int;
    pub fn getchar() -> crate::c_int;
    pub fn ungetc(c: crate::c_int, f: *mut FILE) -> crate::c_int;
    pub fn fgets(s: *mut crate::c_char, n: crate::c_int, f: *mut FILE) -> *mut crate::c_char;
    pub fn fputc(c: crate::c_int, f: *mut FILE) -> crate::c_int;
    pub fn putc(c: crate::c_int, f: *mut FILE) -> crate::c_int;
    pub fn putchar(c: crate::c_int) -> crate::c_int;
    pub fn fputs(s: *const crate::c_char, f: *mut FILE) -> crate::c_int;
    pub fn puts(s: *const crate::c_char) -> crate::c_int;
    pub fn fflush(f: *mut FILE) -> crate::c_int;
    pub fn feof(f: *mut FILE) -> crate::c_int;
    pub fn ferror(f: *mut FILE) -> crate::c_int;
    pub fn clearerr(f: *mut FILE);
    pub fn fseek(f: *mut FILE, off: crate::c_long, whence: crate::c_int) -> crate::c_int;
    pub fn ftell(f: *mut FILE) -> crate::c_long;
    pub fn rewind(f: *mut FILE);
    pub fn fgetpos(f: *mut FILE, pos: *mut fpos_t) -> crate::c_int;
    pub fn fsetpos(f: *mut FILE, pos: *const fpos_t) -> crate::c_int;
    pub fn setvbuf(f: *mut FILE, buf: *mut crate::c_char, mode: crate::c_int, size: usize) -> crate::c_int;
    pub fn setbuf(f: *mut FILE, buf: *mut crate::c_char);
    pub fn printf(fmt: *const crate::c_char, ...) -> crate::c_int;
    pub fn fprintf(f: *mut FILE, fmt: *const crate::c_char, ...) -> crate::c_int;
    pub fn sprintf(buf: *mut crate::c_char, fmt: *const crate::c_char, ...) -> crate::c_int;
    pub fn snprintf(buf: *mut crate::c_char, n: usize, fmt: *const crate::c_char, ...) -> crate::c_int;
    pub fn vprintf(fmt: *const crate::c_char, ap: *mut __va_list_tag) -> crate::c_int;
    pub fn vfprintf(f: *mut FILE, fmt: *const crate::c_char, ap: *mut __va_list_tag) -> crate::c_int;
    pub fn vsprintf(buf: *mut crate::c_char, fmt: *const crate::c_char, ap: *mut __va_list_tag) -> crate::c_int;
    pub fn vsnprintf(buf: *mut crate::c_char, n: usize, fmt: *const crate::c_char, ap: *mut __va_list_tag) -> crate::c_int;
    pub fn fscanf(f: *mut FILE, fmt: *const crate::c_char, ...) -> crate::c_int;
    pub fn scanf(fmt: *const crate::c_char, ...) -> crate::c_int;
    pub fn sscanf(s: *const crate::c_char, fmt: *const crate::c_char, ...) -> crate::c_int;
    pub fn vfscanf(f: *mut FILE, fmt: *const crate::c_char, ap: *mut __va_list_tag) -> crate::c_int;
    pub fn vscanf(fmt: *const crate::c_char, ap: *mut __va_list_tag) -> crate::c_int;
    pub fn vsscanf(s: *const crate::c_char, fmt: *const crate::c_char, ap: *mut __va_list_tag) -> crate::c_int;
    pub fn perror(msg: *const crate::c_char);
    pub fn remove(path: *const crate::c_char) -> crate::c_int;
    pub fn rename(from: *const crate::c_char, to: *const crate::c_char) -> crate::c_int;
    pub fn tmpfile() -> *mut FILE;
    pub fn tmpnam(s: *mut crate::c_char) -> *mut crate::c_char;
    pub fn mbrtoc8(pc8: *mut char8_t, s: *const crate::c_char, n: usize, ps: *mut mbstate_t) -> usize;
    pub fn c8rtomb(s: *mut crate::c_char, c8: char8_t, ps: *mut mbstate_t) -> usize;
    pub fn mbrtoc16(pc16: *mut char16_t, s: *const crate::c_char, n: usize, ps: *mut mbstate_t) -> usize;
    pub fn c16rtomb(s: *mut crate::c_char, c16: char16_t, ps: *mut mbstate_t) -> usize;
    pub fn mbrtoc32(pc32: *mut char32_t, s: *const crate::c_char, n: usize, ps: *mut mbstate_t) -> usize;
    pub fn c32rtomb(s: *mut crate::c_char, c32: char32_t, ps: *mut mbstate_t) -> usize;
    pub fn fwprintf(f: *mut FILE, fmt: *const wchar_t, ...) -> crate::c_int;
    pub fn fwscanf(f: *mut FILE, fmt: *const wchar_t, ...) -> crate::c_int;
    pub fn swprintf(s: *mut wchar_t, n: usize, fmt: *const wchar_t, ...) -> crate::c_int;
    pub fn swscanf(s: *const wchar_t, fmt: *const wchar_t, ...) -> crate::c_int;
    pub fn vfwprintf(f: *mut FILE, fmt: *const wchar_t, ap: *mut __va_list_tag) -> crate::c_int;
    pub fn vfwscanf(f: *mut FILE, fmt: *const wchar_t, ap: *mut __va_list_tag) -> crate::c_int;
    pub fn vswprintf(s: *mut wchar_t, n: usize, fmt: *const wchar_t, ap: *mut __va_list_tag) -> crate::c_int;
    pub fn vswscanf(s: *const wchar_t, fmt: *const wchar_t, ap: *mut __va_list_tag) -> crate::c_int;
    pub fn vwprintf(fmt: *const wchar_t, ap: *mut __va_list_tag) -> crate::c_int;
    pub fn vwscanf(fmt: *const wchar_t, ap: *mut __va_list_tag) -> crate::c_int;
    pub fn wprintf(fmt: *const wchar_t, ...) -> crate::c_int;
    pub fn wscanf(fmt: *const wchar_t, ...) -> crate::c_int;
    pub fn fgetwc(f: *mut FILE) -> wint_t;
    pub fn fgetws(s: *mut wchar_t, n: crate::c_int, f: *mut FILE) -> *mut wchar_t;
    pub fn fputwc(c: wchar_t, f: *mut FILE) -> wint_t;
    pub fn fputws(s: *const wchar_t, f: *mut FILE) -> crate::c_int;
    pub fn fwide(f: *mut FILE, mode: crate::c_int) -> crate::c_int;
    pub fn getwc(f: *mut FILE) -> wint_t;
    pub fn getwchar() -> wint_t;
    pub fn putwc(c: wchar_t, f: *mut FILE) -> wint_t;
    pub fn putwchar(c: wchar_t) -> wint_t;
    pub fn ungetwc(c: wint_t, f: *mut FILE) -> wint_t;
    pub fn wcstod(s: *const wchar_t, end: *mut *mut wchar_t) -> f64;
    pub fn wcstof(s: *const wchar_t, end: *mut *mut wchar_t) -> f32;
    pub fn wcstol(s: *const wchar_t, end: *mut *mut wchar_t, base: crate::c_int) -> crate::c_long;
    pub fn wcstoll(s: *const wchar_t, end: *mut *mut wchar_t, base: crate::c_int) -> crate::c_longlong;
    pub fn wcstoul(s: *const wchar_t, end: *mut *mut wchar_t, base: crate::c_int) -> crate::c_ulong;
    pub fn wcstoull(s: *const wchar_t, end: *mut *mut wchar_t, base: crate::c_int) -> crate::c_ulonglong;
    pub fn wcscpy(d: *mut wchar_t, s: *const wchar_t) -> *mut wchar_t;
    pub fn wcsncpy(d: *mut wchar_t, s: *const wchar_t, n: usize) -> *mut wchar_t;
    pub fn wmemcpy(d: *mut wchar_t, s: *const wchar_t, n: usize) -> *mut wchar_t;
    pub fn wmemmove(d: *mut wchar_t, s: *const wchar_t, n: usize) -> *mut wchar_t;
    pub fn wcscat(d: *mut wchar_t, s: *const wchar_t) -> *mut wchar_t;
    pub fn wcsncat(d: *mut wchar_t, s: *const wchar_t, n: usize) -> *mut wchar_t;
    pub fn wcscmp(a: *const wchar_t, b: *const wchar_t) -> crate::c_int;
    pub fn wcscoll(a: *const wchar_t, b: *const wchar_t) -> crate::c_int;
    pub fn wcsncmp(a: *const wchar_t, b: *const wchar_t, n: usize) -> crate::c_int;
    pub fn wcsxfrm(d: *mut wchar_t, s: *const wchar_t, n: usize) -> usize;
    pub fn wmemcmp(a: *const wchar_t, b: *const wchar_t, n: usize) -> crate::c_int;
    pub fn wcschr(s: *const wchar_t, c: wchar_t) -> *mut wchar_t;
    pub fn wcscspn(s: *const wchar_t, reject: *const wchar_t) -> usize;
    pub fn wcspbrk(s: *const wchar_t, accept: *const wchar_t) -> *mut wchar_t;
    pub fn wcsrchr(s: *const wchar_t, c: wchar_t) -> *mut wchar_t;
    pub fn wcsspn(s: *const wchar_t, accept: *const wchar_t) -> usize;
    pub fn wcsstr(h: *const wchar_t, n: *const wchar_t) -> *mut wchar_t;
    pub fn wcstok(s: *mut wchar_t, delim: *const wchar_t, save: *mut *mut wchar_t) -> *mut wchar_t;
    pub fn wmemchr(s: *const wchar_t, c: wchar_t, n: usize) -> *mut wchar_t;
    pub fn wcslen(s: *const wchar_t) -> usize;
    pub fn wmemset(s: *mut wchar_t, c: wchar_t, n: usize) -> *mut wchar_t;
    pub fn wcsftime(s: *mut wchar_t, max: usize, fmt: *const wchar_t, tm: *const tm) -> usize;
    pub fn btowc(c: crate::c_int) -> wint_t;
    pub fn wctob(c: wint_t) -> crate::c_int;
    pub fn mbsinit(ps: *const mbstate_t) -> crate::c_int;
    pub fn mbrlen(s: *const crate::c_char, n: usize, ps: *mut mbstate_t) -> usize;
    pub fn mbrtowc(pwc: *mut wchar_t, s: *const crate::c_char, n: usize, ps: *mut mbstate_t) -> usize;
    pub fn wcrtomb(s: *mut crate::c_char, wc: wchar_t, ps: *mut mbstate_t) -> usize;
    pub fn mbsrtowcs(dst: *mut wchar_t, src: *mut *const crate::c_char, len: usize, ps: *mut mbstate_t) -> usize;
    pub fn wcsrtombs(dst: *mut crate::c_char, src: *mut *const wchar_t, len: usize, ps: *mut mbstate_t) -> usize;
    pub fn iswalnum(c: wint_t) -> crate::c_int;
    pub fn iswalpha(c: wint_t) -> crate::c_int;
    pub fn iswblank(c: wint_t) -> crate::c_int;
    pub fn iswcntrl(c: wint_t) -> crate::c_int;
    pub fn iswdigit(c: wint_t) -> crate::c_int;
    pub fn iswgraph(c: wint_t) -> crate::c_int;
    pub fn iswlower(c: wint_t) -> crate::c_int;
    pub fn iswprint(c: wint_t) -> crate::c_int;
    pub fn iswpunct(c: wint_t) -> crate::c_int;
    pub fn iswspace(c: wint_t) -> crate::c_int;
    pub fn iswupper(c: wint_t) -> crate::c_int;
    pub fn iswxdigit(c: wint_t) -> crate::c_int;
    pub fn iswctype(c: wint_t, type_: wctype_t) -> crate::c_int;
    pub fn wctype(name: *const crate::c_char) -> wctype_t;
    pub fn towlower(c: wint_t) -> wint_t;
    pub fn towupper(c: wint_t) -> wint_t;
    pub fn towctrans(c: wint_t, trans: wctrans_t) -> wint_t;
    pub fn wctrans(name: *const crate::c_char) -> wctrans_t;
}
pub mod signatures {
    #[allow(unused_imports)]
    use super::*;
    pub type malloc_usage = unsafe extern "C" fn(*mut usize, *mut usize);
    pub type n_memory_reserve = unsafe extern "C" fn(usize, usize, crate::c_int, u32, *mut *mut crate::c_void) -> n_result;
    pub type n_memory_commit = unsafe extern "C" fn(*mut crate::c_void, usize, crate::c_int) -> n_result;
    pub type n_memory_decommit = unsafe extern "C" fn(*mut crate::c_void, usize) -> n_result;
    pub type n_memory_protect = unsafe extern "C" fn(*mut crate::c_void, usize, crate::c_int) -> n_result;
    pub type n_memory_written = unsafe extern "C" fn(*mut crate::c_void, usize, *mut u64, u32) -> n_result;
    pub type n_memory_release = unsafe extern "C" fn(*mut crate::c_void, usize) -> n_result;
    pub type n_code_create = unsafe extern "C" fn(*mut crate::c_void, usize, *mut n_handle) -> n_result;
    pub type n_code_install = unsafe extern "C" fn(n_handle, *const kabi_code_install) -> n_result;
    pub type n_code_remove = unsafe extern "C" fn(n_handle, usize, usize) -> n_result;
    pub type n_code_place = unsafe extern "C" fn(*const crate::c_void, usize, *mut *mut crate::c_void) -> n_result;
    pub type n_memory_address_end = unsafe extern "C" fn() -> u64;
    pub type n_image_load = unsafe extern "C" fn(n_handle, n_handle, *const crate::c_char, u32, u32, *mut *const kabi_image) -> n_result;
    pub type n_image_load_dependency = unsafe extern "C" fn(n_handle, n_handle, *mut *const kabi_image) -> n_result;
    pub type n_extension_load = unsafe extern "C" fn(*const crate::c_char, u32, *const crate::c_char, *mut *const kabi_image) -> n_result;
    pub type n_image_failure = unsafe extern "C" fn(*mut kabi_link_failure) -> n_result;
    pub type n_binding_table_create = unsafe extern "C" fn(u32, *const n_handle, usize) -> n_handle;
    pub type n_image_users = unsafe extern "C" fn(n_handle, *mut i64, usize) -> n_result;
    pub type n_image_symbol = unsafe extern "C" fn(*const kabi_image, *const crate::c_char, *const crate::c_char) -> *mut crate::c_void;
    pub type n_image_for_address = unsafe extern "C" fn(*const crate::c_void) -> *const kabi_image;
    pub type n_image_for_provider = unsafe extern "C" fn(*const crate::c_char, u32) -> *const kabi_image;
    pub type n_image_prepare = unsafe extern "C" fn(*const kabi_image_range, usize) -> n_result;
    pub type n_image_release = unsafe extern "C" fn(*const kabi_image_range, usize) -> n_result;
    pub type n_process_built = unsafe extern "C" fn(*const crate::c_char, u32) -> n_result;
    pub type n_tls_module_create = unsafe extern "C" fn(usize, usize, *const crate::c_void, usize) -> n_result;
    pub type __nos_tls_resolve = unsafe extern "C" fn();
    pub type n_tls_module_release = unsafe extern "C" fn(u32) -> n_result;
    pub type n_shared_create = unsafe extern "C" fn(usize) -> n_handle;
    pub type n_shared_reserve = unsafe extern "C" fn(usize) -> n_handle;
    pub type n_shared_map = unsafe extern "C" fn(n_handle, usize, crate::c_int, *mut *mut crate::c_void) -> n_result;
    pub type n_result_text = unsafe extern "C" fn(n_result) -> *const crate::c_char;
    pub type n_handle_close = unsafe extern "C" fn(n_handle) -> n_result;
    pub type n_handle_kind = unsafe extern "C" fn(n_handle) -> n_result;
    pub type n_handle_duplicate = unsafe extern "C" fn(n_handle) -> n_handle;
    pub type n_document_open = unsafe extern "C" fn(*const crate::c_char, crate::c_int) -> n_handle;
    pub type n_document_read_at = unsafe extern "C" fn(n_handle, u64, *mut crate::c_void, usize) -> n_result;
    pub type n_document_write_at = unsafe extern "C" fn(n_handle, u64, *const crate::c_void, usize) -> n_result;
    pub type n_document_size = unsafe extern "C" fn(n_handle) -> n_result;
    pub type n_document_info = unsafe extern "C" fn(n_handle, *mut kabi_entry) -> n_result;
    pub type n_document_set_size = unsafe extern "C" fn(n_handle, u64) -> n_result;
    pub type n_document_set_modified = unsafe extern "C" fn(n_handle, i64) -> n_result;
    pub type n_document_claim = unsafe extern "C" fn(n_handle, crate::c_int, bool) -> n_result;
    pub type n_document_release = unsafe extern "C" fn(n_handle) -> n_result;
    pub type n_document_claim_range = unsafe extern "C" fn(n_handle, u64, u64, crate::c_int, bool) -> n_result;
    pub type n_document_release_range = unsafe extern "C" fn(n_handle, u64, u64) -> n_result;
    pub type n_document_memory = unsafe extern "C" fn(n_handle, u32, usize, bool) -> n_handle;
    pub type n_document_map = unsafe extern "C" fn(n_handle, u64, usize) -> n_handle;
    pub type n_document_commit = unsafe extern "C" fn(n_handle, crate::c_int) -> n_result;
    pub type n_document_save = unsafe extern "C" fn(*const crate::c_char, *const crate::c_void, usize) -> n_result;
    pub type n_document_append = unsafe extern "C" fn(*const crate::c_char, *const crate::c_void, usize) -> n_result;
    pub type n_document_load = unsafe extern "C" fn(*const crate::c_char, *mut *mut crate::c_void, *mut usize) -> n_result;
    pub type n_entry_info = unsafe extern "C" fn(*const crate::c_char, *mut kabi_entry) -> n_result;
    pub type n_store_space = unsafe extern "C" fn(*mut kabi_store_space) -> n_result;
    pub type n_entry_remove = unsafe extern "C" fn(*const crate::c_char) -> n_result;
    pub type n_entry_set_owner = unsafe extern "C" fn(*const crate::c_char, u32) -> n_result;
    pub type n_entry_set_modified = unsafe extern "C" fn(*const crate::c_char, i64) -> n_result;
    pub type n_entry_move = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char) -> n_result;
    pub type n_entry_replace = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char) -> n_result;
    pub type n_entry_watch = unsafe extern "C" fn(*const crate::c_char, u32) -> n_handle;
    pub type n_folder_create = unsafe extern "C" fn(*const crate::c_char) -> n_result;
    pub type n_folder_list = unsafe extern "C" fn(*const crate::c_char, *mut kabi_entry, usize, u64) -> n_result;
    pub type n_folder_entries = unsafe extern "C" fn(*const crate::c_char, *mut *mut kabi_entry) -> n_result;
    pub type n_channel_pair = unsafe extern "C" fn(*mut n_handle) -> n_result;
    pub type n_channel_send = unsafe extern "C" fn(n_handle, *const crate::c_void, usize, n_handle) -> n_result;
    pub type n_channel_receive = unsafe extern "C" fn(n_handle, *mut crate::c_void, usize, crate::c_int, *mut n_handle) -> n_result;
    pub type n_channel_receive_from = unsafe extern "C" fn(n_handle, *mut crate::c_void, usize, crate::c_int, *mut kabi_channel_message) -> n_result;
    pub type n_identity_self = unsafe extern "C" fn(*mut kabi_identity) -> n_result;
    pub type n_channel_peer = unsafe extern "C" fn(n_handle, *mut kabi_identity) -> n_result;
    pub type n_program_identity = unsafe extern "C" fn(*mut crate::c_char, usize) -> n_result;
    pub type n_generation_open = unsafe extern "C" fn(u32, u32) -> n_handle;
    pub type n_generation_watch = unsafe extern "C" fn() -> n_handle;
    pub type n_package_file_create = unsafe extern "C" fn(n_handle) -> n_handle;
    pub type n_package_file_seal = unsafe extern "C" fn(n_handle, n_handle, *const kabi_package_hash) -> n_handle;
    pub type n_package_file_open = unsafe extern "C" fn(n_handle, *const kabi_package_hash) -> n_handle;
    pub type n_package_file_repair = unsafe extern "C" fn(n_handle, *const kabi_package_hash, n_handle) -> n_result;
    pub type n_package_file_remove = unsafe extern "C" fn(n_handle, *const kabi_package_hash) -> n_result;
    pub type n_package_file_list = unsafe extern "C" fn(n_handle, *const kabi_package_hash, *mut kabi_package_hash, usize) -> n_result;
    pub type n_generation_install = unsafe extern "C" fn(n_handle, *const kabi_package_hash, usize, *mut kabi_package_hash, u64) -> n_result;
    pub type n_generation_list = unsafe extern "C" fn(n_handle, u32, *mut kabi_generation_item, usize) -> n_result;
    pub type n_generation_scopes = unsafe extern "C" fn(n_handle, *mut u32, usize) -> n_result;
    pub type n_cap_derive = unsafe extern "C" fn(n_handle, kabi_cap) -> n_handle;
    pub type n_cap_kind = unsafe extern "C" fn(n_handle) -> n_result;
    pub type n_cap_find = unsafe extern "C" fn(kabi_cap) -> n_handle;
    pub type n_caps_list = unsafe extern "C" fn(*mut i32) -> usize;
    pub type n_inlet_connect = unsafe extern "C" fn(n_handle) -> n_handle;
    pub type n_inlet_accept = unsafe extern "C" fn(n_handle, crate::c_int) -> n_handle;
    pub type n_service_connect = unsafe extern "C" fn(*const crate::c_char) -> n_handle;
    pub type n_service_listen = unsafe extern "C" fn(*const crate::c_char) -> n_handle;
    pub type n_service_register = unsafe extern "C" fn(n_handle) -> n_handle;
    pub type n_app_launch = unsafe extern "C" fn(*const crate::c_char, *const kabi_launch) -> n_handle;
    pub type n_launch_terminal = unsafe extern "C" fn(*const kabi_launch) -> u32;
    pub type n_app_result = unsafe extern "C" fn(n_handle, u64, *mut kabi_app_end) -> n_result;
    pub type n_app_end_text = unsafe extern "C" fn(*mut crate::c_char, usize, *const kabi_app_end) -> usize;
    pub type n_app_abort = unsafe extern "C" fn(usize) -> !;
    pub type n_app_stop = unsafe extern "C" fn(n_handle, crate::c_int) -> n_result;
    pub type n_app_self = unsafe extern "C" fn() -> n_result;
    pub type n_app_parent = unsafe extern "C" fn() -> n_result;
    pub type n_app_open = unsafe extern "C" fn(i64) -> n_handle;
    pub type n_system_log_open = unsafe extern "C" fn() -> n_handle;
    pub type n_app_id = unsafe extern "C" fn(n_handle) -> n_result;
    pub type n_app_ended = unsafe extern "C" fn(i64) -> bool;
    pub type n_app_info = unsafe extern "C" fn(n_handle, *mut kabi_app_info) -> n_result;
    pub type n_app_stats = unsafe extern "C" fn(n_handle, *mut kabi_app_stats) -> n_result;
    pub type n_app_children = unsafe extern "C" fn(*mut i64, usize) -> n_result;
    pub type n_thread_state = unsafe extern "C" fn(crate::c_int) -> n_result;
    pub type n_hal_claim = unsafe extern "C" fn(n_handle, u32, *const crate::c_char) -> n_handle;
    pub type n_hal_claim_wait = unsafe extern "C" fn(n_handle, u32, *const crate::c_char) -> n_handle;
    pub type n_hal_end_dirty = unsafe extern "C" fn(n_handle) -> n_result;
    pub type n_hal_claim_resources = unsafe extern "C" fn(n_handle, *mut kabi_hal_resource, usize) -> n_result;
    pub type n_hal_map = unsafe extern "C" fn(n_handle, u32) -> n_handle;
    pub type n_hal_interrupts = unsafe extern "C" fn(n_handle, *const kabi_hal_interrupt_want, u32) -> n_result;
    pub type n_hal_interrupt_take = unsafe extern "C" fn(n_handle, u64, *const u64, *mut u64, u32) -> n_result;
    pub type n_hal_bus_call = unsafe extern "C" fn(n_handle, u32, *const crate::c_void, usize, *mut crate::c_void, usize) -> n_result;
    pub type n_hal_offer = unsafe extern "C" fn(n_handle, u32, u32, *const crate::c_char) -> n_result;
    pub type n_hal_offer_withdraw = unsafe extern "C" fn(n_handle, u32, u32) -> n_result;
    pub type n_hal_power_wait = unsafe extern "C" fn(n_handle, u64) -> n_result;
    pub type n_hal_power_done = unsafe extern "C" fn(n_handle, bool) -> n_result;
    pub type n_hal_acpi_eval = unsafe extern "C" fn(n_handle, u32, *const crate::c_char, *const kabi_acpi_value, u32, *const crate::c_void, usize, *mut crate::c_void, usize) -> n_result;
    pub type n_hal_acpi_notify_take = unsafe extern "C" fn(n_handle, u64, *mut kabi_hal_acpi_notify) -> n_result;
    pub type n_hal_peer_offer = unsafe extern "C" fn(n_handle, u32, u64, u64, u32) -> n_result;
    pub type n_hal_peer_withdraw = unsafe extern "C" fn(n_handle, u32, u64) -> n_result;
    pub type n_hal_peer_map = unsafe extern "C" fn(n_handle, *mut kabi_hal_peer_map) -> n_handle;
    pub type n_hal_pci_info = unsafe extern "C" fn(n_handle, *mut kabi_hal_pci_info) -> n_result;
    pub type n_hal_pci_config_read = unsafe extern "C" fn(n_handle, u64, u32, u32) -> n_result;
    pub type n_hal_pci_config_write = unsafe extern "C" fn(n_handle, u32, u32, u32) -> n_result;
    pub type n_display_driver_add = unsafe extern "C" fn(n_handle, *const kabi_display_driver_info) -> n_handle;
    pub type n_display_driver_connector = unsafe extern "C" fn(n_handle, u32, *const kabi_display_link, *const crate::c_void, usize) -> n_result;
    pub type n_display_driver_connector_add = unsafe extern "C" fn(n_handle, *const kabi_display_branch) -> n_result;
    pub type n_display_driver_connector_remove = unsafe extern "C" fn(n_handle, u32) -> n_result;
    pub type n_display_driver_take = unsafe extern "C" fn(n_handle, *mut kabi_display_request, usize, u64) -> n_result;
    pub type n_display_driver_answer = unsafe extern "C" fn(n_handle, u64, n_result, *const kabi_display_buffer_place) -> n_result;
    pub type n_display_driver_events = unsafe extern "C" fn(n_handle, *const kabi_display_event, usize) -> n_result;
    pub type n_hid_add = unsafe extern "C" fn(n_handle, *const kabi_hid_device_info) -> n_handle;
    pub type n_hid_reports = unsafe extern "C" fn(n_handle, *const crate::c_void, usize) -> n_result;
    pub type n_hid_take = unsafe extern "C" fn(n_handle, *mut kabi_hid_request, usize, u64) -> n_result;
    pub type n_hid_answer = unsafe extern "C" fn(n_handle, u64, n_result, *const crate::c_void, usize) -> n_result;
    pub type n_audio_port_add = unsafe extern "C" fn(n_handle, *const kabi_audio_port_spec) -> n_handle;
    pub type n_audio_port_take = unsafe extern "C" fn(n_handle, *mut kabi_audio_port_want) -> n_result;
    pub type n_audio_port_period = unsafe extern "C" fn(n_handle, *const kabi_audio_port_position) -> n_result;
    pub type n_audio_port_state = unsafe extern "C" fn(n_handle, *const kabi_audio_port_state) -> n_result;
    pub type n_net_driver_add = unsafe extern "C" fn(n_handle, *const kabi_net_driver_info, *mut n_handle) -> n_handle;
    pub type n_net_driver_kick = unsafe extern "C" fn(n_handle) -> n_result;
    pub type n_net_driver_link = unsafe extern "C" fn(n_handle, bool, u64) -> n_result;
    pub type n_dma_create = unsafe extern "C" fn(n_handle, usize, crate::c_uint, u32, i32) -> n_handle;
    pub type n_dma_addresses = unsafe extern "C" fn(n_handle, usize, *mut u64, usize) -> n_result;
    pub type n_cpu_write_combining_drain = unsafe extern "C" fn();
    pub type n_cpu_cache_write_back = unsafe extern "C" fn(*const crate::c_void, usize);
    pub type n_shared_view = unsafe extern "C" fn(n_handle, usize, usize, u32) -> n_handle;
    pub type n_shared_view_access = unsafe extern "C" fn(n_handle, usize, usize, u32, u32) -> n_handle;
    pub type n_shared_compose = unsafe extern "C" fn(*const kabi_shared_range, usize, u32) -> n_handle;
    pub type n_shared_revoke = unsafe extern "C" fn(n_handle) -> n_result;
    pub type n_pager_create = unsafe extern "C" fn(usize, *mut n_handle) -> n_handle;
    pub type n_pager_take = unsafe extern "C" fn(n_handle, *mut kabi_pager_fault, usize, u64) -> n_result;
    pub type n_pager_supply = unsafe extern "C" fn(n_handle, *const kabi_pager_supply, usize) -> n_result;
    pub type n_pager_revoke = unsafe extern "C" fn(n_handle, u64, u64, u32) -> n_result;
    pub type n_pager_fail = unsafe extern "C" fn(n_handle, u64, u64) -> n_result;
    pub type n_audio_open = unsafe extern "C" fn(*const kabi_audio_format, *mut *mut n_audio_stream) -> n_result;
    pub type n_audio_submit = unsafe extern "C" fn(*mut n_audio_stream, *const crate::c_void, usize, u32) -> n_result;
    pub type n_audio_status = unsafe extern "C" fn(*mut n_audio_stream, *mut kabi_audio_status) -> n_result;
    pub type n_audio_flush = unsafe extern "C" fn(*mut n_audio_stream) -> n_result;
    pub type n_audio_close = unsafe extern "C" fn(*mut n_audio_stream);
    pub type n_audio_outputs = unsafe extern "C" fn(*mut *mut kabi_audio_output) -> n_result;
    pub type n_audio_inputs = unsafe extern "C" fn(*mut *mut kabi_audio_output) -> n_result;
    pub type n_audio_output_label = unsafe extern "C" fn(*const kabi_audio_output, usize, *const kabi_audio_output, *mut crate::c_char, usize);
    pub type n_audio_output_name = unsafe extern "C" fn() -> *mut crate::c_char;
    pub type n_audio_input_name = unsafe extern "C" fn() -> *mut crate::c_char;
    pub type n_audio_capture_open = unsafe extern "C" fn(*const kabi_audio_format, *mut *mut n_audio_capture) -> n_result;
    pub type n_audio_capture_start = unsafe extern "C" fn(*mut n_audio_capture) -> n_result;
    pub type n_audio_capture_stop = unsafe extern "C" fn(*mut n_audio_capture) -> n_result;
    pub type n_audio_capture_read = unsafe extern "C" fn(*mut n_audio_capture, *mut crate::c_void, usize, u32) -> n_result;
    pub type n_audio_capture_status = unsafe extern "C" fn(*mut n_audio_capture, *mut kabi_audio_capture_status) -> n_result;
    pub type n_audio_capture_close = unsafe extern "C" fn(*mut n_audio_capture);
    pub type n_audio_permits = unsafe extern "C" fn(*mut *mut kabi_audio_permit) -> n_result;
    pub type n_audio_permit = unsafe extern "C" fn(u32, u64, u32) -> n_result;
    pub type n_audio_output_watch = unsafe extern "C" fn() -> n_handle;
    pub type n_audio_output_watch_take = unsafe extern "C" fn(n_handle) -> n_result;
    pub type n_audio_device_list = unsafe extern "C" fn(n_handle, *mut crate::c_void, usize) -> n_result;
    pub type n_audio_device_open = unsafe extern "C" fn(n_handle, u32, *const kabi_audio_device_format, *mut kabi_audio_device_ring) -> n_handle;
    pub type n_audio_device_run = unsafe extern "C" fn(n_handle, crate::c_int) -> n_result;
    pub type n_audio_device_status = unsafe extern "C" fn(n_handle, *mut kabi_audio_device_status) -> n_result;
    pub type n_audio_device_route = unsafe extern "C" fn(n_handle, u32) -> n_result;
    pub type n_audio_device_watch = unsafe extern "C" fn(n_handle) -> n_handle;
    pub type n_settings_apply = unsafe extern "C" fn(n_handle, u32, u32, *const crate::c_void, usize) -> n_result;
    pub type n_settings_effective = unsafe extern "C" fn(u32, u32, *mut crate::c_void, usize) -> n_result;
    pub type n_settings_describe = unsafe extern "C" fn(u32, u32, *mut kabi_setting_desc) -> n_result;
    pub type n_settings_watch = unsafe extern "C" fn(u32) -> n_handle;
    pub type n_watch_take = unsafe extern "C" fn(n_handle) -> n_result;
    pub type n_events_create = unsafe extern "C" fn() -> n_handle;
    pub type n_events_watch = unsafe extern "C" fn(n_handle, n_handle, u32, u64) -> n_result;
    pub type n_events_watch_address = unsafe extern "C" fn(n_handle, *mut u32, u32, u64) -> n_result;
    pub type n_events_timer = unsafe extern "C" fn(n_handle, u64, u64, u64) -> n_result;
    pub type n_events_unwatch = unsafe extern "C" fn(n_handle, u64) -> n_result;
    pub type n_events_wait = unsafe extern "C" fn(n_handle, *mut kabi_event, usize, u64) -> n_result;
    pub type n_clock_monotonic = unsafe extern "C" fn() -> u64;
    pub type n_clock_boot = unsafe extern "C" fn() -> u64;
    pub type n_clock_wall = unsafe extern "C" fn() -> i64;
    pub type n_clock_tsc_hz = unsafe extern "C" fn() -> u64;
    pub type n_clock_after = unsafe extern "C" fn(u64) -> u64;
    pub type n_clock_machine_offset = unsafe extern "C" fn(*mut i32) -> i64;
    pub type n_clock_watch = unsafe extern "C" fn() -> n_handle;
    pub type n_time_zone_user = unsafe extern "C" fn() -> *const n_time_zone;
    pub type n_time_zone_find = unsafe extern "C" fn(*const crate::c_char) -> *const n_time_zone;
    pub type n_time_zone_name_at = unsafe extern "C" fn(usize) -> *const crate::c_char;
    pub type n_time_zone_name = unsafe extern "C" fn(*const n_time_zone) -> *const crate::c_char;
    pub type n_time_zone_offset = unsafe extern "C" fn(*const n_time_zone, i64, *mut super::n_time_zone_offset);
    pub type n_time_zone_instants = unsafe extern "C" fn(*const n_time_zone, i64, *mut i64) -> usize;
    pub type n_time_zone_transition_after = unsafe extern "C" fn(*const n_time_zone, i64) -> i64;
    pub type n_time_zone_listed = unsafe extern "C" fn(usize) -> *const n_time_zone;
    pub type n_time_zone_countries = unsafe extern "C" fn(*const n_time_zone) -> *const crate::c_char;
    pub type n_app_cpu_ns = unsafe extern "C" fn() -> u64;
    pub type n_app_memory = unsafe extern "C" fn() -> u64;
    pub type n_sleep_until = unsafe extern "C" fn(u64);
    pub type n_random = unsafe extern "C" fn(*mut crate::c_void, usize) -> n_result;
    pub type n_path_is_complete = unsafe extern "C" fn(*const crate::c_char) -> bool;
    pub type n_path_join = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char, *mut crate::c_char, usize) -> n_result;
    pub type n_path_complete = unsafe extern "C" fn(*const crate::c_char, *mut crate::c_char, usize) -> n_result;
    pub type n_folder = unsafe extern "C" fn() -> *const crate::c_char;
    pub type n_program_path = unsafe extern "C" fn() -> *const crate::c_char;
    pub type n_folder_set = unsafe extern "C" fn(*const crate::c_char) -> n_result;
    pub type n_path_name = unsafe extern "C" fn(*const crate::c_char) -> *const crate::c_char;
    pub type n_path_from_url = unsafe extern "C" fn(*const crate::c_char, *mut crate::c_char, usize) -> n_result;
    pub type n_path_to_url = unsafe extern "C" fn(*const crate::c_char, *mut crate::c_char, usize) -> n_result;
    pub type n_user_folder = unsafe extern "C" fn() -> *const crate::c_char;
    pub type n_temp_folder = unsafe extern "C" fn() -> *const crate::c_char;
    pub type n_app_data_folder = unsafe extern "C" fn(*mut crate::c_char, usize) -> n_result;
    pub type n_input = unsafe extern "C" fn() -> n_handle;
    pub type n_output = unsafe extern "C" fn() -> n_handle;
    pub type n_log = unsafe extern "C" fn() -> n_handle;
    pub type n_terminal = unsafe extern "C" fn(n_handle) -> bool;
    pub type n_stream_handle = unsafe extern "C" fn(*mut FILE) -> n_handle;
    pub type n_terminal_size = unsafe extern "C" fn(n_handle, *mut super::n_terminal_size) -> n_result;
    pub type n_interrupts = unsafe extern "C" fn() -> n_handle;
    pub type n_interrupts_take = unsafe extern "C" fn() -> bool;
    pub type n_interrupts_claim = unsafe extern "C" fn();
    pub type n_interrupts_release = unsafe extern "C" fn();
    pub type n_arguments = unsafe extern "C" fn(*mut crate::c_int) -> *mut *mut crate::c_char;
    pub type n_environment = unsafe extern "C" fn() -> *const *mut crate::c_char;
    pub type n_process_list = unsafe extern "C" fn(*mut kabi_procinfo, crate::c_int) -> n_result;
    pub type n_processes = unsafe extern "C" fn(*mut *mut kabi_procinfo) -> n_result;
    pub type n_machine_info = unsafe extern "C" fn(*mut kabi_sysinfo) -> n_result;
    pub type cpu_info = unsafe extern "C" fn(*mut kabi_cpuinfo) -> n_result;
    pub type n_cpu_interrupts = unsafe extern "C" fn(*mut kabi_cpu_interrupts, u32) -> n_result;
    pub type thread_create = unsafe extern "C" fn(::core::option::Option<unsafe extern "C" fn(*mut crate::c_void)>, *mut crate::c_void) -> n_result;
    pub type thread_create_sized = unsafe extern "C" fn(::core::option::Option<unsafe extern "C" fn(*mut crate::c_void)>, *mut crate::c_void, usize) -> n_result;
    pub type thread_join = unsafe extern "C" fn(crate::c_int) -> n_result;
    pub type thread_detach = unsafe extern "C" fn(crate::c_int) -> n_result;
    pub type n_thread_name = unsafe extern "C" fn(*const crate::c_char) -> n_result;
    pub type thread_exit = unsafe extern "C" fn() -> !;
    pub type thread_id = unsafe extern "C" fn() -> crate::c_int;
    pub type n_thread_schedule = unsafe extern "C" fn(crate::c_int, u32, u64) -> n_result;
    pub type n_thread_schedule_deadline = unsafe extern "C" fn(n_handle, crate::c_int, u64, u32, u64) -> n_result;
    pub type n_thread_stats = unsafe extern "C" fn(crate::c_int, *mut kabi_thread_stats) -> n_result;
    pub type thread_stack_bounds = unsafe extern "C" fn(*mut usize, *mut usize) -> n_result;
    pub type wait_on_address = unsafe extern "C" fn(*mut u32, u32, u64) -> n_result;
    pub type wait_on_address64 = unsafe extern "C" fn(*mut u64, u64, u64) -> n_result;
    pub type wake_address = unsafe extern "C" fn(*mut u32, crate::c_uint) -> n_result;
    pub type n_yield = unsafe extern "C" fn();
    pub type cpu_index = unsafe extern "C" fn() -> crate::c_uint;
    pub type n_cpu_spin_hint = unsafe extern "C" fn();
    pub type n_cpu_fence_all = unsafe extern "C" fn();
    pub type n_cpu_fence_reads = unsafe extern "C" fn();
    pub type n_cpu_fence_writes = unsafe extern "C" fn();
    pub type n_power_request = unsafe extern "C" fn(n_handle, u32) -> n_result;
    pub type n_power_events = unsafe extern "C" fn(n_handle, *mut kabi_power_events) -> n_result;
    pub type n_power_events_watch = unsafe extern "C" fn(n_handle) -> n_handle;
    pub type n_power_windows = unsafe extern "C" fn(n_handle, bool, *mut crate::c_char, usize) -> n_result;
    pub type n_power_say = unsafe extern "C" fn(n_handle, *const kabi_power_state) -> n_result;
    pub type n_power_windows_watch = unsafe extern "C" fn(n_handle) -> n_handle;
    pub type n_power_windows_watch_take = unsafe extern "C" fn(n_handle) -> n_result;
    pub type n_hal_list = unsafe extern "C" fn(u64, *mut crate::c_void, usize) -> n_result;
    pub type n_hal_watch = unsafe extern "C" fn() -> n_handle;
    pub type n_hal_ledger_update = unsafe extern "C" fn(*mut n_hal_ledger) -> n_result;
    pub type n_hal_ledger_index = unsafe extern "C" fn(*const n_hal_ledger, u32) -> u32;
    pub type n_hal_ledger_find = unsafe extern "C" fn(*const n_hal_ledger, u32) -> *const kabi_hal_device;
    pub type n_hal_ledger_free = unsafe extern "C" fn(*mut n_hal_ledger);
    pub type n_device_open = unsafe extern "C" fn(u32, *const crate::c_char, n_handle) -> n_handle;
    pub type n_device_request = unsafe extern "C" fn(n_handle, *mut kabi_device_call) -> n_result;
    pub type n_device_map = unsafe extern "C" fn(n_handle, u32) -> n_handle;
    pub type run_wait = unsafe extern "C" fn(*const crate::c_char, *const *mut crate::c_char, *mut kabi_app_end) -> n_result;
    pub type find_program = unsafe extern "C" fn(*const crate::c_char, *mut crate::c_char, usize) -> bool;
    pub type n_nos_open = unsafe extern "C" fn(*const crate::c_char, *mut n_nos_document) -> n_result;
    pub type n_nos_close = unsafe extern "C" fn(*mut n_nos_document);
    pub type n_line_read = unsafe extern "C" fn(*const crate::c_char, *mut crate::c_char, usize, crate::c_int, ::core::option::Option<n_line_complete>) -> crate::c_int;
    pub type n_line_history = unsafe extern "C" fn(usize) -> *const crate::c_char;
    pub type n_net_ip_parse = unsafe extern "C" fn(*const crate::c_char, *mut kabi_net_ip) -> bool;
    pub type n_net_ip_format = unsafe extern "C" fn(*const kabi_net_ip, *mut crate::c_char, usize) -> usize;
    pub type n_net_endpoint_parse = unsafe extern "C" fn(*const crate::c_char, u16, *mut kabi_net_endpoint) -> bool;
    pub type n_net_endpoint_format = unsafe extern "C" fn(*const kabi_net_endpoint, *mut crate::c_char, usize) -> usize;
    pub type n_net_host_literal = unsafe extern "C" fn(*const crate::c_char, *mut kabi_net_ip) -> bool;
    pub type n_net_ip_equal = unsafe extern "C" fn(*const kabi_net_ip, *const kabi_net_ip) -> bool;
    pub type n_net_ip_is_unspecified = unsafe extern "C" fn(*const kabi_net_ip) -> bool;
    pub type n_net_ip_is_loopback = unsafe extern "C" fn(*const kabi_net_ip) -> bool;
    pub type n_net_ip_is_multicast = unsafe extern "C" fn(*const kabi_net_ip) -> bool;
    pub type n_net_ip_is_link_local = unsafe extern "C" fn(*const kabi_net_ip) -> bool;
    pub type n_net_sort_destinations = unsafe extern "C" fn(*mut kabi_net_ip, usize);
    pub type n_net_adapters = unsafe extern "C" fn(*mut kabi_net_adapter, usize) -> n_result;
    pub type n_net_stats = unsafe extern "C" fn(u32, *mut kabi_net_stats) -> n_result;
    pub type n_net_addresses = unsafe extern "C" fn(*mut kabi_net_address, usize) -> n_result;
    pub type n_net_routes = unsafe extern "C" fn(*mut kabi_net_route, usize) -> n_result;
    pub type n_net_neighbors = unsafe extern "C" fn(*mut kabi_net_neighbor, usize) -> n_result;
    pub type n_net_dns_servers = unsafe extern "C" fn(*mut kabi_net_dns, usize) -> n_result;
    pub type n_net_watch = unsafe extern "C" fn() -> n_handle;
    pub type n_net_source = unsafe extern "C" fn(*const kabi_net_ip, *mut kabi_net_ip, *mut u32, u32) -> n_result;
    pub type n_net_address_add = unsafe extern "C" fn(n_handle, *const kabi_net_address) -> n_result;
    pub type n_net_address_remove = unsafe extern "C" fn(n_handle, u32, *const kabi_net_ip) -> n_result;
    pub type n_net_route_add = unsafe extern "C" fn(n_handle, *const kabi_net_route) -> n_result;
    pub type n_net_route_remove = unsafe extern "C" fn(n_handle, *const kabi_net_route) -> n_result;
    pub type n_net_dns_set = unsafe extern "C" fn(n_handle, u32, u8, *const kabi_net_dns, usize) -> n_result;
    pub type n_net_adapter_config = unsafe extern "C" fn(n_handle, u32, *const kabi_net_adapter_config) -> n_result;
    pub type n_net_stable_secret = unsafe extern "C" fn(n_handle, *const crate::c_void, usize) -> n_result;
    pub type net_wait_up = unsafe extern "C" fn(u64) -> bool;
    pub type n_net_wait = unsafe extern "C" fn(n_handle, u32, u64, n_handle) -> n_result;
    pub type udp_open = unsafe extern "C" fn(*const kabi_net_endpoint) -> n_handle;
    pub type udp_open_on = unsafe extern "C" fn(n_handle, u32, *const kabi_net_endpoint) -> n_handle;
    pub type udp_open_group = unsafe extern "C" fn(*const kabi_net_endpoint, n_handle, u32) -> n_handle;
    pub type udp_send_to = unsafe extern "C" fn(n_handle, *const kabi_net_endpoint, *const crate::c_void, usize) -> n_result;
    pub type udp_receive_from = unsafe extern "C" fn(n_handle, *mut crate::c_void, usize, *mut kabi_net_received) -> n_result;
    pub type udp_receive = unsafe extern "C" fn(n_handle, *mut crate::c_void, usize, *mut kabi_net_received, u64, n_handle) -> n_result;
    pub type udp_join = unsafe extern "C" fn(n_handle, *const kabi_net_ip, u32, bool) -> n_result;
    pub type tcp_connect_start = unsafe extern "C" fn(*const kabi_net_endpoint, *const kabi_net_endpoint) -> n_handle;
    pub type tcp_result = unsafe extern "C" fn(n_handle) -> n_result;
    pub type tcp_connect = unsafe extern "C" fn(*const kabi_net_endpoint, u64, n_handle) -> n_handle;
    pub type n_net_connect = unsafe extern "C" fn(*const crate::c_char, u16, u64, n_handle, *mut n_net_connect_info) -> n_handle;
    pub type tcp_listen = unsafe extern "C" fn(*const kabi_net_endpoint, crate::c_int) -> n_handle;
    pub type tcp_accept = unsafe extern "C" fn(n_handle, *mut kabi_net_endpoint, u64) -> n_handle;
    pub type tcp_status = unsafe extern "C" fn(n_handle, *mut kabi_net_tcp_status) -> n_result;
    pub type tcp_options = unsafe extern "C" fn(n_handle, *const kabi_net_tcp_options, *mut kabi_net_tcp_options) -> n_result;
    pub type tcp_finish = unsafe extern "C" fn(n_handle) -> n_result;
    pub type tcp_cancel = unsafe extern "C" fn(n_handle) -> n_result;
    pub type tcp_recv = unsafe extern "C" fn(n_handle, *mut crate::c_void, usize, u64) -> n_result;
    pub type tcp_recv_cancellable = unsafe extern "C" fn(n_handle, *mut crate::c_void, usize, u64, n_handle) -> n_result;
    pub type tcp_send_until = unsafe extern "C" fn(n_handle, *const crate::c_void, usize, u64) -> n_result;
    pub type tcp_send_cancellable = unsafe extern "C" fn(n_handle, *const crate::c_void, usize, u64, n_handle) -> n_result;
    pub type tcp_send_some = unsafe extern "C" fn(n_handle, *const crate::c_void, usize) -> n_result;
    pub type n_net_endpoints = unsafe extern "C" fn(n_handle, *mut kabi_net_endpoint, *mut kabi_net_endpoint) -> n_result;
    pub type n_net_ring_map = unsafe extern "C" fn(n_handle, u64, *mut n_net_ring_view) -> n_result;
    pub type n_net_ring_consumed = unsafe extern "C" fn(n_handle, *mut n_net_ring_view, u64, u64, n_handle) -> n_result;
    pub type n_net_ring_unmap = unsafe extern "C" fn(*mut n_net_ring_view) -> n_result;
    pub type echo_open = unsafe extern "C" fn(u32) -> n_handle;
    pub type echo_send = unsafe extern "C" fn(n_handle, *const kabi_net_echo) -> n_result;
    pub type echo_receive = unsafe extern "C" fn(n_handle, *mut kabi_net_echo) -> n_result;
    pub type net_ping = unsafe extern "C" fn(*const kabi_net_ip, u16, u8, u64, n_handle) -> n_result;
    pub type l2_open = unsafe extern "C" fn(n_handle, u32, u16) -> n_handle;
    pub type l2_send = unsafe extern "C" fn(n_handle, *const u8, *const crate::c_void, usize) -> n_result;
    pub type l2_receive_from = unsafe extern "C" fn(n_handle, *mut crate::c_void, usize, *mut kabi_net_l2_frame) -> n_result;
    pub type l2_receive = unsafe extern "C" fn(n_handle, *mut crate::c_void, usize, *mut kabi_net_l2_frame, u64, n_handle) -> n_result;
    pub type l2_join = unsafe extern "C" fn(n_handle, *const u8, bool) -> n_result;
    pub type gui_available = unsafe extern "C" fn() -> bool;
    pub type n_compositor_running = unsafe extern "C" fn() -> bool;
    pub type n_compositor_wait_ready = unsafe extern "C" fn(u64) -> n_result;
    pub type screen_size = unsafe extern "C" fn(*mut crate::c_int, *mut crate::c_int) -> n_result;
    pub type win_open = unsafe extern "C" fn(crate::c_int, crate::c_int, *const crate::c_char, crate::c_int, *mut *mut window_t) -> n_result;
    pub type win_close = unsafe extern "C" fn(*mut window_t);
    pub type win_update = unsafe extern "C" fn(*mut window_t) -> n_result;
    pub type win_update_rect = unsafe extern "C" fn(*mut window_t, crate::c_int, crate::c_int, crate::c_int, crate::c_int) -> n_result;
    pub type win_begin_frame = unsafe extern "C" fn(*mut window_t) -> n_result;
    pub type n_win_info = unsafe extern "C" fn(n_handle, *mut kabi_win_info) -> n_result;
    pub type n_win_id = unsafe extern "C" fn(*mut window_t) -> u32;
    pub type n_win_surface_set = unsafe extern "C" fn(n_handle, crate::c_uint, *const kabi_win_surface) -> n_result;
    pub type n_win_acquire = unsafe extern "C" fn(n_handle, u64) -> n_result;
    pub type n_win_submit = unsafe extern "C" fn(n_handle, crate::c_uint, n_handle, u64, u32) -> n_result;
    pub type n_win_frame_rate = unsafe extern "C" fn(n_handle, u32) -> n_result;
    pub type win_resize = unsafe extern "C" fn(*mut window_t, crate::c_int, crate::c_int) -> n_result;
    pub type win_set_title = unsafe extern "C" fn(*mut window_t, *const crate::c_char) -> n_result;
    pub type win_move = unsafe extern "C" fn(*mut window_t, crate::c_int, crate::c_int) -> n_result;
    pub type win_state = unsafe extern "C" fn(*mut window_t) -> n_result;
    pub type win_fullscreen = unsafe extern "C" fn(*mut window_t, bool) -> n_result;
    pub type win_direct = unsafe extern "C" fn(*mut window_t, bool) -> n_result;
    pub type win_frame = unsafe extern "C" fn(*mut window_t) -> n_result;
    pub type win_frame_rate = unsafe extern "C" fn(*mut window_t, u32) -> n_result;
    pub type win_pointer = unsafe extern "C" fn(*mut window_t, *const kabi_win_pointer) -> n_result;
    pub type win_pointer_shape = unsafe extern "C" fn(*mut window_t, u32) -> n_result;
    pub type win_pointer_lock = unsafe extern "C" fn(*mut window_t, bool) -> n_result;
    pub type n_input_devices = unsafe extern "C" fn(*mut *mut n_input_device) -> n_result;
    pub type n_input_device_find = unsafe extern "C" fn(u32, *mut n_input_device) -> n_result;
    pub type win_event = unsafe extern "C" fn(*mut window_t, *mut kabi_gui_event, u64) -> n_result;
    pub type n_key_translate = unsafe extern "C" fn(*mut kabi_gui_event);
    pub type n_key_vt_bytes = unsafe extern "C" fn(u32, u32, *mut crate::c_char) -> usize;
    pub type n_console_receive = unsafe extern "C" fn(n_handle, *mut crate::c_void, usize, u32) -> n_result;
    pub type clipboard_set = unsafe extern "C" fn(*const crate::c_char, usize) -> n_result;
    pub type clipboard_get = unsafe extern "C" fn(*mut crate::c_char, usize) -> n_result;
    pub type gui_launch = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char) -> n_result;
    pub type sound_effect = unsafe extern "C" fn(crate::c_int, crate::c_int, crate::c_int, crate::c_int) -> bool;
    pub type wav_open = unsafe extern "C" fn(*mut wav, *const crate::c_char) -> wav_problem;
    pub type wav_close = unsafe extern "C" fn(*mut wav);
    pub type wav_seek = unsafe extern "C" fn(*mut wav, u32);
    pub type wav_read = unsafe extern "C" fn(*mut wav, *mut i16, crate::c_int) -> crate::c_int;
    pub type wav_ms = unsafe extern "C" fn(*const wav, u32) -> u32;
    pub type n_store_private_open = unsafe extern "C" fn(n_handle, u32, u32, crate::c_int) -> n_handle;
    pub type n_service_ready = unsafe extern "C" fn() -> n_result;
    pub type n_service_session = unsafe extern "C" fn(u32, u32, u32) -> n_result;
    pub type n_accounts_call = unsafe extern "C" fn(*const kabi_accounts_request, *mut kabi_accounts_reply) -> n_result;
    pub type n_accounts_list = unsafe extern "C" fn(*mut *mut kabi_account) -> n_result;
    pub type n_services_list = unsafe extern "C" fn(*mut *mut kabi_service_status) -> n_result;
    pub type n_services_control = unsafe extern "C" fn(u32, *const crate::c_char, *const crate::c_char) -> n_result;
    pub type n_session_end = unsafe extern "C" fn() -> n_result;
    pub type n_session_stop = unsafe extern "C" fn(n_handle, u32) -> n_result;
    pub type n_document_ask_open = unsafe extern "C" fn(*const crate::c_char, *mut crate::c_char, usize) -> n_result;
    pub type n_document_ask_save = unsafe extern "C" fn(*const crate::c_char, *mut crate::c_char, usize) -> n_result;
    pub type n_document_ask_folder = unsafe extern "C" fn(*const crate::c_char, *mut crate::c_char, usize) -> n_result;
    pub type n_document_ask_open_many = unsafe extern "C" fn(*const crate::c_char, *mut *mut crate::c_char) -> n_result;
    pub type n_programs_list = unsafe extern "C" fn(*mut *mut n_program) -> n_result;
    pub type n_programs_claims = unsafe extern "C" fn(*mut *mut n_program_claim) -> n_result;
    pub type n_program_by_number = unsafe extern "C" fn(u64, u32, *mut *mut n_program) -> n_result;
    pub type n_program_place = unsafe extern "C" fn(u32, u32) -> n_result;
    pub type n_program_run = unsafe extern "C" fn(*const n_program, *const crate::c_char) -> n_result;
    pub type n_program_open_document = unsafe extern "C" fn(*const crate::c_char) -> n_result;
    pub type n_program_choose = unsafe extern "C" fn(u32, *const crate::c_char) -> n_result;
    pub type n_program_commands = unsafe extern "C" fn(*const crate::c_char, *mut *mut n_program_command) -> n_result;
    pub type n_machine_power = unsafe extern "C" fn(u32) -> n_result;
    pub type n_machine_choose = unsafe extern "C" fn(u32) -> n_result;
    pub type n_machine_screen = unsafe extern "C" fn(u32, *mut *mut u32, *mut crate::c_int, *mut crate::c_int) -> n_result;
    pub type net_resolve = unsafe extern "C" fn(*const crate::c_char, u32, *mut kabi_net_ip, usize, *mut kabi_dns_result, *const kabi_net_endpoint, n_handle) -> n_result;
    pub type n_net_lookup_start = unsafe extern "C" fn(*const crate::c_char, u32, *const kabi_net_endpoint) -> *mut n_net_lookup;
    pub type n_net_lookup_handle = unsafe extern "C" fn(*const n_net_lookup) -> n_handle;
    pub type n_net_lookup_take = unsafe extern "C" fn(*mut n_net_lookup, *mut n_net_answer) -> n_result;
    pub type n_net_lookup_free = unsafe extern "C" fn(*mut n_net_lookup);
    pub type net_proxy_for = unsafe extern "C" fn(*const crate::c_char, *mut crate::c_char, usize, *mut u16) -> bool;
    pub type n_network_links = unsafe extern "C" fn(*mut *mut kabi_network_link) -> n_result;
    pub type n_clock_wall_step = unsafe extern "C" fn(n_handle, i64) -> n_result;
    pub type n_clock_wall_slew = unsafe extern "C" fn(n_handle, i64, u32) -> n_result;
    pub type n_rtc_zone = unsafe extern "C" fn(n_handle, i32) -> n_result;
    pub type n_rtc_read = unsafe extern "C" fn(n_handle, *mut i64) -> n_result;
    pub type n_rtc_write = unsafe extern "C" fn(n_handle, i32) -> n_result;
    pub type n_setting_device = unsafe extern "C" fn(*const crate::c_char) -> u64;
    pub type n_setting_get = unsafe extern "C" fn(kabi_setting_id, *mut crate::c_void, usize) -> n_result;
    pub type n_setting_get_int = unsafe extern "C" fn(kabi_setting_id, *mut i32) -> n_result;
    pub type n_setting_set = unsafe extern "C" fn(kabi_setting_id, *const crate::c_void, usize, *mut u32) -> n_result;
    pub type n_setting_set_int = unsafe extern "C" fn(kabi_setting_id, i32, *mut u32) -> n_result;
    pub type n_setting_set_if = unsafe extern "C" fn(kabi_setting_id, *const crate::c_void, usize, *const crate::c_void, usize, *mut u32) -> n_result;
    pub type n_setting_try = unsafe extern "C" fn(kabi_setting_id, *const crate::c_void, usize, *const crate::c_void, usize, u32, *mut u32) -> n_result;
    pub type n_setting_preview = unsafe extern "C" fn(kabi_setting_id, *const crate::c_void, usize, *mut u32) -> n_result;
    pub type n_setting_commit = unsafe extern "C" fn(kabi_setting_id, *mut u32) -> n_result;
    pub type n_setting_revert = unsafe extern "C" fn(kabi_setting_id, *mut u32) -> n_result;
    pub type n_setting_watch = unsafe extern "C" fn(u32, u32, *mut super::n_setting_watch) -> n_result;
    pub type n_setting_watch_take = unsafe extern "C" fn(n_handle, *mut kabi_settings_changed) -> n_result;
    pub type n_setting_watch_close = unsafe extern "C" fn(*mut super::n_setting_watch);
    pub type n_setting_list = unsafe extern "C" fn(*mut *mut kabi_setting_decl) -> n_result;
    pub type n_setting_declare = unsafe extern "C" fn(*const kabi_setting_decl, usize, *mut u32) -> n_result;
    pub type n_setting_owner_open = unsafe extern "C" fn(*const kabi_setting_decl, usize) -> n_handle;
    pub type n_setting_owner_declare = unsafe extern "C" fn(n_handle, *const kabi_setting_decl, usize) -> n_result;
    pub type n_setting_owner_take = unsafe extern "C" fn(n_handle, *mut kabi_setting_id, *mut crate::c_void, usize, *mut u32, *mut u32) -> n_result;
    pub type n_setting_owner_answer = unsafe extern "C" fn(n_handle, u32, n_result) -> n_result;
    pub type n_machine_name = unsafe extern "C" fn(*mut crate::c_char, usize) -> n_result;
    pub type n_setting_session = unsafe extern "C" fn(u32) -> n_result;
    pub type timespec_get = unsafe extern "C" fn(*mut timespec, crate::c_int) -> crate::c_int;
    pub type timespec_getres = unsafe extern "C" fn(*mut timespec, crate::c_int) -> crate::c_int;
    pub type time = unsafe extern "C" fn(*mut time_t) -> time_t;
    pub type clock = unsafe extern "C" fn() -> clock_t;
    pub type localtime = unsafe extern "C" fn(*const time_t) -> *mut tm;
    pub type gmtime = unsafe extern "C" fn(*const time_t) -> *mut tm;
    pub type localtime_r = unsafe extern "C" fn(*const time_t, *mut tm) -> *mut tm;
    pub type gmtime_r = unsafe extern "C" fn(*const time_t, *mut tm) -> *mut tm;
    pub type strftime = unsafe extern "C" fn(*mut crate::c_char, usize, *const crate::c_char, *const tm) -> usize;
    pub type mktime = unsafe extern "C" fn(*mut tm) -> time_t;
    pub type timegm = unsafe extern "C" fn(*mut tm) -> time_t;
    pub type difftime = unsafe extern "C" fn(time_t, time_t) -> f64;
    pub type asctime = unsafe extern "C" fn(*const tm) -> *mut crate::c_char;
    pub type ctime = unsafe extern "C" fn(*const time_t) -> *mut crate::c_char;
    pub type n_locale_now = unsafe extern "C" fn(*mut n_locale);
    pub type n_language_now = unsafe extern "C" fn() -> u32;
    pub type n_language_changed = unsafe extern "C" fn(*mut u64) -> bool;
    pub type n_language_watch = unsafe extern "C" fn() -> n_handle;
    pub type n_locale_long_date = unsafe extern "C" fn(*mut crate::c_char, usize, *const tm) -> usize;
    pub type n_locale_languages = unsafe extern "C" fn(*mut crate::c_char, usize) -> usize;
    pub type n_locale_intl = unsafe extern "C" fn() -> *const crate::c_char;
    pub type n_locale_date = unsafe extern "C" fn(*mut crate::c_char, usize, *const tm) -> usize;
    pub type n_locale_time = unsafe extern "C" fn(*mut crate::c_char, usize, *const tm, bool) -> usize;
    pub type n_locale_day = unsafe extern "C" fn(*mut crate::c_char, usize, *const tm) -> usize;
    pub type n_locale_number = unsafe extern "C" fn(*mut crate::c_char, usize, crate::c_longlong) -> usize;
    pub type n_locale_result = unsafe extern "C" fn(n_result) -> *const crate::c_char;
    pub type n_locale_link_failure = unsafe extern "C" fn(*mut crate::c_char, usize, *const kabi_link_failure) -> usize;
    pub type n_locale_weekday = unsafe extern "C" fn(crate::c_int, bool) -> *const crate::c_char;
    pub type n_locale_month = unsafe extern "C" fn(crate::c_int, bool) -> *const crate::c_char;
    pub type call_once = unsafe extern "C" fn(*mut once_flag, ::core::option::Option<unsafe extern "C" fn()>);
    pub type malloc = unsafe extern "C" fn(usize) -> *mut crate::c_void;
    pub type calloc = unsafe extern "C" fn(usize, usize) -> *mut crate::c_void;
    pub type realloc = unsafe extern "C" fn(*mut crate::c_void, usize) -> *mut crate::c_void;
    pub type free = unsafe extern "C" fn(*mut crate::c_void);
    pub type aligned_alloc = unsafe extern "C" fn(usize, usize) -> *mut crate::c_void;
    pub type free_sized = unsafe extern "C" fn(*mut crate::c_void, usize);
    pub type free_aligned_sized = unsafe extern "C" fn(*mut crate::c_void, usize, usize);
    pub type memalignment = unsafe extern "C" fn(*const crate::c_void) -> usize;
    pub type exit = unsafe extern "C" fn(crate::c_int) -> !;
    pub type _Exit = unsafe extern "C" fn(crate::c_int) -> !;
    pub type abort = unsafe extern "C" fn() -> !;
    pub type atexit = unsafe extern "C" fn(::core::option::Option<unsafe extern "C" fn()>) -> crate::c_int;
    pub type quick_exit = unsafe extern "C" fn(crate::c_int) -> !;
    pub type at_quick_exit = unsafe extern "C" fn(::core::option::Option<unsafe extern "C" fn()>) -> crate::c_int;
    pub type atoi = unsafe extern "C" fn(*const crate::c_char) -> crate::c_int;
    pub type atol = unsafe extern "C" fn(*const crate::c_char) -> crate::c_long;
    pub type atof = unsafe extern "C" fn(*const crate::c_char) -> f64;
    pub type strtol = unsafe extern "C" fn(*const crate::c_char, *mut *mut crate::c_char, crate::c_int) -> crate::c_long;
    pub type strtoul = unsafe extern "C" fn(*const crate::c_char, *mut *mut crate::c_char, crate::c_int) -> crate::c_ulong;
    pub type strtoll = unsafe extern "C" fn(*const crate::c_char, *mut *mut crate::c_char, crate::c_int) -> crate::c_longlong;
    pub type strtoull = unsafe extern "C" fn(*const crate::c_char, *mut *mut crate::c_char, crate::c_int) -> crate::c_ulonglong;
    pub type strtod = unsafe extern "C" fn(*const crate::c_char, *mut *mut crate::c_char) -> f64;
    pub type strfromd = unsafe extern "C" fn(*mut crate::c_char, usize, *const crate::c_char, f64) -> crate::c_int;
    pub type strfromf = unsafe extern "C" fn(*mut crate::c_char, usize, *const crate::c_char, f32) -> crate::c_int;
    pub type abs = unsafe extern "C" fn(crate::c_int) -> crate::c_int;
    pub type labs = unsafe extern "C" fn(crate::c_long) -> crate::c_long;
    pub type rand = unsafe extern "C" fn() -> crate::c_int;
    pub type srand = unsafe extern "C" fn(crate::c_uint);
    pub type qsort = unsafe extern "C" fn(*mut crate::c_void, usize, usize, ::core::option::Option<unsafe extern "C" fn(*const crate::c_void, *const crate::c_void) -> crate::c_int>);
    pub type qsort_s = unsafe extern "C" fn(*mut crate::c_void, usize, usize, ::core::option::Option<unsafe extern "C" fn(*const crate::c_void, *const crate::c_void, *mut crate::c_void) -> crate::c_int>, *mut crate::c_void) -> crate::c_int;
    pub type getenv = unsafe extern "C" fn(*const crate::c_char) -> *mut crate::c_char;
    pub type system = unsafe extern "C" fn(*const crate::c_char) -> crate::c_int;
    pub type strtof = unsafe extern "C" fn(*const crate::c_char, *mut *mut crate::c_char) -> f32;
    pub type atoll = unsafe extern "C" fn(*const crate::c_char) -> crate::c_longlong;
    pub type llabs = unsafe extern "C" fn(crate::c_longlong) -> crate::c_longlong;
    pub type div = unsafe extern "C" fn(crate::c_int, crate::c_int) -> div_t;
    pub type ldiv = unsafe extern "C" fn(crate::c_long, crate::c_long) -> ldiv_t;
    pub type lldiv = unsafe extern "C" fn(crate::c_longlong, crate::c_longlong) -> lldiv_t;
    pub type bsearch = unsafe extern "C" fn(*const crate::c_void, *const crate::c_void, usize, usize, ::core::option::Option<unsafe extern "C" fn(*const crate::c_void, *const crate::c_void) -> crate::c_int>) -> *mut crate::c_void;
    pub type mblen = unsafe extern "C" fn(*const crate::c_char, usize) -> crate::c_int;
    pub type mbtowc = unsafe extern "C" fn(*mut wchar_t, *const crate::c_char, usize) -> crate::c_int;
    pub type wctomb = unsafe extern "C" fn(*mut crate::c_char, wchar_t) -> crate::c_int;
    pub type mbstowcs = unsafe extern "C" fn(*mut wchar_t, *const crate::c_char, usize) -> usize;
    pub type wcstombs = unsafe extern "C" fn(*mut crate::c_char, *const wchar_t, usize) -> usize;
    pub type memcpy = unsafe extern "C" fn(*mut crate::c_void, *const crate::c_void, usize) -> *mut crate::c_void;
    pub type memccpy = unsafe extern "C" fn(*mut crate::c_void, *const crate::c_void, crate::c_int, usize) -> *mut crate::c_void;
    pub type memmove = unsafe extern "C" fn(*mut crate::c_void, *const crate::c_void, usize) -> *mut crate::c_void;
    pub type memset = unsafe extern "C" fn(*mut crate::c_void, crate::c_int, usize) -> *mut crate::c_void;
    pub type memset_explicit = unsafe extern "C" fn(*mut crate::c_void, crate::c_int, usize) -> *mut crate::c_void;
    pub type memcmp = unsafe extern "C" fn(*const crate::c_void, *const crate::c_void, usize) -> crate::c_int;
    pub type memchr = unsafe extern "C" fn(*const crate::c_void, crate::c_int, usize) -> *mut crate::c_void;
    pub type strlen = unsafe extern "C" fn(*const crate::c_char) -> usize;
    pub type strcpy = unsafe extern "C" fn(*mut crate::c_char, *const crate::c_char) -> *mut crate::c_char;
    pub type strncpy = unsafe extern "C" fn(*mut crate::c_char, *const crate::c_char, usize) -> *mut crate::c_char;
    pub type strcat = unsafe extern "C" fn(*mut crate::c_char, *const crate::c_char) -> *mut crate::c_char;
    pub type strncat = unsafe extern "C" fn(*mut crate::c_char, *const crate::c_char, usize) -> *mut crate::c_char;
    pub type strcmp = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char) -> crate::c_int;
    pub type strncmp = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char, usize) -> crate::c_int;
    pub type strcoll = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char) -> crate::c_int;
    pub type strxfrm = unsafe extern "C" fn(*mut crate::c_char, *const crate::c_char, usize) -> usize;
    pub type strchr = unsafe extern "C" fn(*const crate::c_char, crate::c_int) -> *mut crate::c_char;
    pub type strrchr = unsafe extern "C" fn(*const crate::c_char, crate::c_int) -> *mut crate::c_char;
    pub type strstr = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char) -> *mut crate::c_char;
    pub type strdup = unsafe extern "C" fn(*const crate::c_char) -> *mut crate::c_char;
    pub type strndup = unsafe extern "C" fn(*const crate::c_char, usize) -> *mut crate::c_char;
    pub type strtok = unsafe extern "C" fn(*mut crate::c_char, *const crate::c_char) -> *mut crate::c_char;
    pub type strspn = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char) -> usize;
    pub type strcspn = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char) -> usize;
    pub type strpbrk = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char) -> *mut crate::c_char;
    pub type strerror = unsafe extern "C" fn(crate::c_int) -> *mut crate::c_char;
    pub type thrd_create = unsafe extern "C" fn(*mut thrd_t, thrd_start_t, *mut crate::c_void) -> crate::c_int;
    pub type thrd_current = unsafe extern "C" fn() -> thrd_t;
    pub type thrd_detach = unsafe extern "C" fn(thrd_t) -> crate::c_int;
    pub type thrd_equal = unsafe extern "C" fn(thrd_t, thrd_t) -> crate::c_int;
    pub type thrd_exit = unsafe extern "C" fn(crate::c_int) -> !;
    pub type thrd_join = unsafe extern "C" fn(thrd_t, *mut crate::c_int) -> crate::c_int;
    pub type thrd_sleep = unsafe extern "C" fn(*const timespec, *mut timespec) -> crate::c_int;
    pub type thrd_yield = unsafe extern "C" fn();
    pub type mtx_init = unsafe extern "C" fn(*mut mtx_t, crate::c_int) -> crate::c_int;
    pub type mtx_destroy = unsafe extern "C" fn(*mut mtx_t);
    pub type mtx_lock = unsafe extern "C" fn(*mut mtx_t) -> crate::c_int;
    pub type mtx_timedlock = unsafe extern "C" fn(*mut mtx_t, *const timespec) -> crate::c_int;
    pub type mtx_trylock = unsafe extern "C" fn(*mut mtx_t) -> crate::c_int;
    pub type mtx_unlock = unsafe extern "C" fn(*mut mtx_t) -> crate::c_int;
    pub type cnd_init = unsafe extern "C" fn(*mut cnd_t) -> crate::c_int;
    pub type cnd_destroy = unsafe extern "C" fn(*mut cnd_t);
    pub type cnd_signal = unsafe extern "C" fn(*mut cnd_t) -> crate::c_int;
    pub type cnd_broadcast = unsafe extern "C" fn(*mut cnd_t) -> crate::c_int;
    pub type cnd_wait = unsafe extern "C" fn(*mut cnd_t, *mut mtx_t) -> crate::c_int;
    pub type cnd_timedwait = unsafe extern "C" fn(*mut cnd_t, *mut mtx_t, *const timespec) -> crate::c_int;
    pub type tss_create = unsafe extern "C" fn(*mut tss_t, tss_dtor_t) -> crate::c_int;
    pub type tss_delete = unsafe extern "C" fn(tss_t);
    pub type tss_get = unsafe extern "C" fn(tss_t) -> *mut crate::c_void;
    pub type tss_set = unsafe extern "C" fn(tss_t, *mut crate::c_void) -> crate::c_int;
    pub type http_target_of = unsafe extern "C" fn(*const crate::c_char, *mut http_target) -> web_url_result;
    pub type http_target_free = unsafe extern "C" fn(*mut http_target);
    pub type http_request = unsafe extern "C" fn(*const http_req, *mut http_resp) -> crate::c_int;
    pub type http_request_limited = unsafe extern "C" fn(*const http_req, *mut http_resp, usize) -> crate::c_int;
    pub type http_request_stream = unsafe extern "C" fn(*const http_req, *mut http_resp, usize, *const http_stream_hooks) -> crate::c_int;
    pub type http_request_stream_timed = unsafe extern "C" fn(*const http_req, *mut http_resp, usize, *const http_stream_hooks, *mut http_transport_timing) -> crate::c_int;
    pub type http_request_stream_ex = unsafe extern "C" fn(*const http_req, *mut http_resp, usize, *const http_stream_hooks, *mut http_transport_timing, *const crate::c_char, *mut http_transport_result) -> crate::c_int;
    pub type http_request_h2_prior_knowledge_ex = unsafe extern "C" fn(*const http_req, *mut http_resp, usize, *const http_stream_hooks, *const crate::c_char, *mut http_transport_result) -> crate::c_int;
    pub type http_pool_clear = unsafe extern "C" fn();
    pub type http_resp_free = unsafe extern "C" fn(*mut http_resp);
    pub type http_response_headers = unsafe extern "C" fn(*const http_resp) -> *const crate::c_char;
    pub type http_response_status_text = unsafe extern "C" fn(*const http_resp) -> *const crate::c_char;
    pub type http_header = unsafe extern "C" fn(*const http_resp, *const crate::c_char, *mut crate::c_char, usize) -> *mut crate::c_char;
    pub type n_errno_slot = unsafe extern "C" fn() -> *mut crate::c_int;
    pub type __assert_failed = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char, crate::c_int, *const crate::c_char) -> !;
    pub type feclearexcept = unsafe extern "C" fn(crate::c_int) -> crate::c_int;
    pub type fegetexceptflag = unsafe extern "C" fn(*mut fexcept_t, crate::c_int) -> crate::c_int;
    pub type feraiseexcept = unsafe extern "C" fn(crate::c_int) -> crate::c_int;
    pub type fesetexceptflag = unsafe extern "C" fn(*const fexcept_t, crate::c_int) -> crate::c_int;
    pub type fesetexcept = unsafe extern "C" fn(crate::c_int) -> crate::c_int;
    pub type fetestexcept = unsafe extern "C" fn(crate::c_int) -> crate::c_int;
    pub type fetestexceptflag = unsafe extern "C" fn(*const fexcept_t, crate::c_int) -> crate::c_int;
    pub type fegetmode = unsafe extern "C" fn(*mut femode_t) -> crate::c_int;
    pub type fesetmode = unsafe extern "C" fn(*const femode_t) -> crate::c_int;
    pub type fegetround = unsafe extern "C" fn() -> crate::c_int;
    pub type fesetround = unsafe extern "C" fn(crate::c_int) -> crate::c_int;
    pub type fegetenv = unsafe extern "C" fn(*mut fenv_t) -> crate::c_int;
    pub type feholdexcept = unsafe extern "C" fn(*mut fenv_t) -> crate::c_int;
    pub type fesetenv = unsafe extern "C" fn(*const fenv_t) -> crate::c_int;
    pub type feupdateenv = unsafe extern "C" fn(*const fenv_t) -> crate::c_int;
    pub type imaxabs = unsafe extern "C" fn(intmax_t) -> intmax_t;
    pub type imaxdiv = unsafe extern "C" fn(intmax_t, intmax_t) -> imaxdiv_t;
    pub type strtoimax = unsafe extern "C" fn(*const crate::c_char, *mut *mut crate::c_char, crate::c_int) -> intmax_t;
    pub type strtoumax = unsafe extern "C" fn(*const crate::c_char, *mut *mut crate::c_char, crate::c_int) -> uintmax_t;
    pub type wcstoimax = unsafe extern "C" fn(*const __nocturne_wchar_t, *mut *mut __nocturne_wchar_t, crate::c_int) -> intmax_t;
    pub type wcstoumax = unsafe extern "C" fn(*const __nocturne_wchar_t, *mut *mut __nocturne_wchar_t, crate::c_int) -> uintmax_t;
    pub type setlocale = unsafe extern "C" fn(crate::c_int, *const crate::c_char) -> *mut crate::c_char;
    pub type localeconv = unsafe extern "C" fn() -> *mut lconv;
    pub type sqrt = unsafe extern "C" fn(f64) -> f64;
    pub type fabs = unsafe extern "C" fn(f64) -> f64;
    pub type sin = unsafe extern "C" fn(f64) -> f64;
    pub type cos = unsafe extern "C" fn(f64) -> f64;
    pub type tan = unsafe extern "C" fn(f64) -> f64;
    pub type atan = unsafe extern "C" fn(f64) -> f64;
    pub type atan2 = unsafe extern "C" fn(f64, f64) -> f64;
    pub type asin = unsafe extern "C" fn(f64) -> f64;
    pub type acos = unsafe extern "C" fn(f64) -> f64;
    pub type exp = unsafe extern "C" fn(f64) -> f64;
    pub type log = unsafe extern "C" fn(f64) -> f64;
    pub type log10 = unsafe extern "C" fn(f64) -> f64;
    pub type log2 = unsafe extern "C" fn(f64) -> f64;
    pub type pow = unsafe extern "C" fn(f64, f64) -> f64;
    pub type floor = unsafe extern "C" fn(f64) -> f64;
    pub type ceil = unsafe extern "C" fn(f64) -> f64;
    pub type round = unsafe extern "C" fn(f64) -> f64;
    pub type trunc = unsafe extern "C" fn(f64) -> f64;
    pub type fmod = unsafe extern "C" fn(f64, f64) -> f64;
    pub type hypot = unsafe extern "C" fn(f64, f64) -> f64;
    pub type sinh = unsafe extern "C" fn(f64) -> f64;
    pub type cosh = unsafe extern "C" fn(f64) -> f64;
    pub type tanh = unsafe extern "C" fn(f64) -> f64;
    pub type erf = unsafe extern "C" fn(f64) -> f64;
    pub type erfc = unsafe extern "C" fn(f64) -> f64;
    pub type sqrtf = unsafe extern "C" fn(f32) -> f32;
    pub type sinf = unsafe extern "C" fn(f32) -> f32;
    pub type cosf = unsafe extern "C" fn(f32) -> f32;
    pub type fabsf = unsafe extern "C" fn(f32) -> f32;
    pub type floorf = unsafe extern "C" fn(f32) -> f32;
    pub type hypotf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type sinhf = unsafe extern "C" fn(f32) -> f32;
    pub type coshf = unsafe extern "C" fn(f32) -> f32;
    pub type tanhf = unsafe extern "C" fn(f32) -> f32;
    pub type asinhf = unsafe extern "C" fn(f32) -> f32;
    pub type acoshf = unsafe extern "C" fn(f32) -> f32;
    pub type atanhf = unsafe extern "C" fn(f32) -> f32;
    pub type log10f = unsafe extern "C" fn(f32) -> f32;
    pub type cbrtf = unsafe extern "C" fn(f32) -> f32;
    pub type expm1f = unsafe extern "C" fn(f32) -> f32;
    pub type log1pf = unsafe extern "C" fn(f32) -> f32;
    pub type ldexp = unsafe extern "C" fn(f64, crate::c_int) -> f64;
    pub type ldexpf = unsafe extern "C" fn(f32, crate::c_int) -> f32;
    pub type scalbn = unsafe extern "C" fn(f64, crate::c_int) -> f64;
    pub type frexp = unsafe extern "C" fn(f64, *mut crate::c_int) -> f64;
    pub type ilogb = unsafe extern "C" fn(f64) -> crate::c_int;
    pub type ilogbf = unsafe extern "C" fn(f32) -> crate::c_int;
    pub type logb = unsafe extern "C" fn(f64) -> f64;
    pub type logbf = unsafe extern "C" fn(f32) -> f32;
    pub type modf = unsafe extern "C" fn(f64, *mut f64) -> f64;
    pub type copysign = unsafe extern "C" fn(f64, f64) -> f64;
    pub type fmin = unsafe extern "C" fn(f64, f64) -> f64;
    pub type fmax = unsafe extern "C" fn(f64, f64) -> f64;
    pub type fminf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type fmaxf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type lround = unsafe extern "C" fn(f64) -> crate::c_long;
    pub type exp2 = unsafe extern "C" fn(f64) -> f64;
    pub type cbrt = unsafe extern "C" fn(f64) -> f64;
    pub type ceilf = unsafe extern "C" fn(f32) -> f32;
    pub type roundf = unsafe extern "C" fn(f32) -> f32;
    pub type truncf = unsafe extern "C" fn(f32) -> f32;
    pub type powf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type expf = unsafe extern "C" fn(f32) -> f32;
    pub type logf = unsafe extern "C" fn(f32) -> f32;
    pub type tanf = unsafe extern "C" fn(f32) -> f32;
    pub type atan2f = unsafe extern "C" fn(f32, f32) -> f32;
    pub type acosf = unsafe extern "C" fn(f32) -> f32;
    pub type asinf = unsafe extern "C" fn(f32) -> f32;
    pub type atanf = unsafe extern "C" fn(f32) -> f32;
    pub type fmodf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type lrint = unsafe extern "C" fn(f64) -> crate::c_long;
    pub type lrintf = unsafe extern "C" fn(f32) -> crate::c_long;
    pub type llrint = unsafe extern "C" fn(f64) -> crate::c_longlong;
    pub type llrintf = unsafe extern "C" fn(f32) -> crate::c_longlong;
    pub type rint = unsafe extern "C" fn(f64) -> f64;
    pub type rintf = unsafe extern "C" fn(f32) -> f32;
    pub type lroundf = unsafe extern "C" fn(f32) -> crate::c_long;
    pub type llround = unsafe extern "C" fn(f64) -> crate::c_longlong;
    pub type llroundf = unsafe extern "C" fn(f32) -> crate::c_longlong;
    pub type roundeven = unsafe extern "C" fn(f64) -> f64;
    pub type roundevenf = unsafe extern "C" fn(f32) -> f32;
    pub type copysignf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type frexpf = unsafe extern "C" fn(f32, *mut crate::c_int) -> f32;
    pub type log2f = unsafe extern "C" fn(f32) -> f32;
    pub type exp2f = unsafe extern "C" fn(f32) -> f32;
    pub type nan = unsafe extern "C" fn(*const crate::c_char) -> f64;
    pub type nanf = unsafe extern "C" fn(*const crate::c_char) -> f32;
    pub type nextafter = unsafe extern "C" fn(f64, f64) -> f64;
    pub type nextafterf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type fma = unsafe extern "C" fn(f64, f64, f64) -> f64;
    pub type fmaf = unsafe extern "C" fn(f32, f32, f32) -> f32;
    pub type nearbyint = unsafe extern "C" fn(f64) -> f64;
    pub type nearbyintf = unsafe extern "C" fn(f32) -> f32;
    pub type expm1 = unsafe extern "C" fn(f64) -> f64;
    pub type log1p = unsafe extern "C" fn(f64) -> f64;
    pub type acosh = unsafe extern "C" fn(f64) -> f64;
    pub type asinh = unsafe extern "C" fn(f64) -> f64;
    pub type atanh = unsafe extern "C" fn(f64) -> f64;
    pub type setjmp = unsafe extern "C" fn(*mut crate::c_long) -> crate::c_int;
    pub type longjmp = unsafe extern "C" fn(*mut crate::c_long, crate::c_int) -> !;
    pub type signal = unsafe extern "C" fn(crate::c_int, __n_signal_handler) -> __n_signal_handler;
    pub type raise = unsafe extern "C" fn(crate::c_int) -> crate::c_int;
    pub type stdc_leading_zeros_uc = unsafe extern "C" fn(crate::c_uchar) -> crate::c_uint;
    pub type stdc_leading_zeros_us = unsafe extern "C" fn(crate::c_ushort) -> crate::c_uint;
    pub type stdc_leading_zeros_ui = unsafe extern "C" fn(crate::c_uint) -> crate::c_uint;
    pub type stdc_leading_zeros_ul = unsafe extern "C" fn(crate::c_ulong) -> crate::c_uint;
    pub type stdc_leading_zeros_ull = unsafe extern "C" fn(crate::c_ulonglong) -> crate::c_uint;
    pub type stdc_leading_ones_uc = unsafe extern "C" fn(crate::c_uchar) -> crate::c_uint;
    pub type stdc_leading_ones_us = unsafe extern "C" fn(crate::c_ushort) -> crate::c_uint;
    pub type stdc_leading_ones_ui = unsafe extern "C" fn(crate::c_uint) -> crate::c_uint;
    pub type stdc_leading_ones_ul = unsafe extern "C" fn(crate::c_ulong) -> crate::c_uint;
    pub type stdc_leading_ones_ull = unsafe extern "C" fn(crate::c_ulonglong) -> crate::c_uint;
    pub type stdc_trailing_zeros_uc = unsafe extern "C" fn(crate::c_uchar) -> crate::c_uint;
    pub type stdc_trailing_zeros_us = unsafe extern "C" fn(crate::c_ushort) -> crate::c_uint;
    pub type stdc_trailing_zeros_ui = unsafe extern "C" fn(crate::c_uint) -> crate::c_uint;
    pub type stdc_trailing_zeros_ul = unsafe extern "C" fn(crate::c_ulong) -> crate::c_uint;
    pub type stdc_trailing_zeros_ull = unsafe extern "C" fn(crate::c_ulonglong) -> crate::c_uint;
    pub type stdc_trailing_ones_uc = unsafe extern "C" fn(crate::c_uchar) -> crate::c_uint;
    pub type stdc_trailing_ones_us = unsafe extern "C" fn(crate::c_ushort) -> crate::c_uint;
    pub type stdc_trailing_ones_ui = unsafe extern "C" fn(crate::c_uint) -> crate::c_uint;
    pub type stdc_trailing_ones_ul = unsafe extern "C" fn(crate::c_ulong) -> crate::c_uint;
    pub type stdc_trailing_ones_ull = unsafe extern "C" fn(crate::c_ulonglong) -> crate::c_uint;
    pub type stdc_first_leading_zero_uc = unsafe extern "C" fn(crate::c_uchar) -> crate::c_uint;
    pub type stdc_first_leading_zero_us = unsafe extern "C" fn(crate::c_ushort) -> crate::c_uint;
    pub type stdc_first_leading_zero_ui = unsafe extern "C" fn(crate::c_uint) -> crate::c_uint;
    pub type stdc_first_leading_zero_ul = unsafe extern "C" fn(crate::c_ulong) -> crate::c_uint;
    pub type stdc_first_leading_zero_ull = unsafe extern "C" fn(crate::c_ulonglong) -> crate::c_uint;
    pub type stdc_first_leading_one_uc = unsafe extern "C" fn(crate::c_uchar) -> crate::c_uint;
    pub type stdc_first_leading_one_us = unsafe extern "C" fn(crate::c_ushort) -> crate::c_uint;
    pub type stdc_first_leading_one_ui = unsafe extern "C" fn(crate::c_uint) -> crate::c_uint;
    pub type stdc_first_leading_one_ul = unsafe extern "C" fn(crate::c_ulong) -> crate::c_uint;
    pub type stdc_first_leading_one_ull = unsafe extern "C" fn(crate::c_ulonglong) -> crate::c_uint;
    pub type stdc_first_trailing_zero_uc = unsafe extern "C" fn(crate::c_uchar) -> crate::c_uint;
    pub type stdc_first_trailing_zero_us = unsafe extern "C" fn(crate::c_ushort) -> crate::c_uint;
    pub type stdc_first_trailing_zero_ui = unsafe extern "C" fn(crate::c_uint) -> crate::c_uint;
    pub type stdc_first_trailing_zero_ul = unsafe extern "C" fn(crate::c_ulong) -> crate::c_uint;
    pub type stdc_first_trailing_zero_ull = unsafe extern "C" fn(crate::c_ulonglong) -> crate::c_uint;
    pub type stdc_first_trailing_one_uc = unsafe extern "C" fn(crate::c_uchar) -> crate::c_uint;
    pub type stdc_first_trailing_one_us = unsafe extern "C" fn(crate::c_ushort) -> crate::c_uint;
    pub type stdc_first_trailing_one_ui = unsafe extern "C" fn(crate::c_uint) -> crate::c_uint;
    pub type stdc_first_trailing_one_ul = unsafe extern "C" fn(crate::c_ulong) -> crate::c_uint;
    pub type stdc_first_trailing_one_ull = unsafe extern "C" fn(crate::c_ulonglong) -> crate::c_uint;
    pub type stdc_count_zeros_uc = unsafe extern "C" fn(crate::c_uchar) -> crate::c_uint;
    pub type stdc_count_zeros_us = unsafe extern "C" fn(crate::c_ushort) -> crate::c_uint;
    pub type stdc_count_zeros_ui = unsafe extern "C" fn(crate::c_uint) -> crate::c_uint;
    pub type stdc_count_zeros_ul = unsafe extern "C" fn(crate::c_ulong) -> crate::c_uint;
    pub type stdc_count_zeros_ull = unsafe extern "C" fn(crate::c_ulonglong) -> crate::c_uint;
    pub type stdc_count_ones_uc = unsafe extern "C" fn(crate::c_uchar) -> crate::c_uint;
    pub type stdc_count_ones_us = unsafe extern "C" fn(crate::c_ushort) -> crate::c_uint;
    pub type stdc_count_ones_ui = unsafe extern "C" fn(crate::c_uint) -> crate::c_uint;
    pub type stdc_count_ones_ul = unsafe extern "C" fn(crate::c_ulong) -> crate::c_uint;
    pub type stdc_count_ones_ull = unsafe extern "C" fn(crate::c_ulonglong) -> crate::c_uint;
    pub type stdc_bit_width_uc = unsafe extern "C" fn(crate::c_uchar) -> crate::c_uint;
    pub type stdc_bit_width_us = unsafe extern "C" fn(crate::c_ushort) -> crate::c_uint;
    pub type stdc_bit_width_ui = unsafe extern "C" fn(crate::c_uint) -> crate::c_uint;
    pub type stdc_bit_width_ul = unsafe extern "C" fn(crate::c_ulong) -> crate::c_uint;
    pub type stdc_bit_width_ull = unsafe extern "C" fn(crate::c_ulonglong) -> crate::c_uint;
    pub type stdc_has_single_bit_uc = unsafe extern "C" fn(crate::c_uchar) -> bool;
    pub type stdc_has_single_bit_us = unsafe extern "C" fn(crate::c_ushort) -> bool;
    pub type stdc_has_single_bit_ui = unsafe extern "C" fn(crate::c_uint) -> bool;
    pub type stdc_has_single_bit_ul = unsafe extern "C" fn(crate::c_ulong) -> bool;
    pub type stdc_has_single_bit_ull = unsafe extern "C" fn(crate::c_ulonglong) -> bool;
    pub type stdc_bit_floor_uc = unsafe extern "C" fn(crate::c_uchar) -> crate::c_uchar;
    pub type stdc_bit_floor_us = unsafe extern "C" fn(crate::c_ushort) -> crate::c_ushort;
    pub type stdc_bit_floor_ui = unsafe extern "C" fn(crate::c_uint) -> crate::c_uint;
    pub type stdc_bit_floor_ul = unsafe extern "C" fn(crate::c_ulong) -> crate::c_ulong;
    pub type stdc_bit_floor_ull = unsafe extern "C" fn(crate::c_ulonglong) -> crate::c_ulonglong;
    pub type stdc_bit_ceil_uc = unsafe extern "C" fn(crate::c_uchar) -> crate::c_uchar;
    pub type stdc_bit_ceil_us = unsafe extern "C" fn(crate::c_ushort) -> crate::c_ushort;
    pub type stdc_bit_ceil_ui = unsafe extern "C" fn(crate::c_uint) -> crate::c_uint;
    pub type stdc_bit_ceil_ul = unsafe extern "C" fn(crate::c_ulong) -> crate::c_ulong;
    pub type stdc_bit_ceil_ull = unsafe extern "C" fn(crate::c_ulonglong) -> crate::c_ulonglong;
    pub type fopen = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char) -> *mut FILE;
    pub type freopen = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char, *mut FILE) -> *mut FILE;
    pub type fclose = unsafe extern "C" fn(*mut FILE) -> crate::c_int;
    pub type fread = unsafe extern "C" fn(*mut crate::c_void, usize, usize, *mut FILE) -> usize;
    pub type fwrite = unsafe extern "C" fn(*const crate::c_void, usize, usize, *mut FILE) -> usize;
    pub type fgetc = unsafe extern "C" fn(*mut FILE) -> crate::c_int;
    pub type getc = unsafe extern "C" fn(*mut FILE) -> crate::c_int;
    pub type getchar = unsafe extern "C" fn() -> crate::c_int;
    pub type ungetc = unsafe extern "C" fn(crate::c_int, *mut FILE) -> crate::c_int;
    pub type fgets = unsafe extern "C" fn(*mut crate::c_char, crate::c_int, *mut FILE) -> *mut crate::c_char;
    pub type fputc = unsafe extern "C" fn(crate::c_int, *mut FILE) -> crate::c_int;
    pub type putc = unsafe extern "C" fn(crate::c_int, *mut FILE) -> crate::c_int;
    pub type putchar = unsafe extern "C" fn(crate::c_int) -> crate::c_int;
    pub type fputs = unsafe extern "C" fn(*const crate::c_char, *mut FILE) -> crate::c_int;
    pub type puts = unsafe extern "C" fn(*const crate::c_char) -> crate::c_int;
    pub type fflush = unsafe extern "C" fn(*mut FILE) -> crate::c_int;
    pub type feof = unsafe extern "C" fn(*mut FILE) -> crate::c_int;
    pub type ferror = unsafe extern "C" fn(*mut FILE) -> crate::c_int;
    pub type clearerr = unsafe extern "C" fn(*mut FILE);
    pub type fseek = unsafe extern "C" fn(*mut FILE, crate::c_long, crate::c_int) -> crate::c_int;
    pub type ftell = unsafe extern "C" fn(*mut FILE) -> crate::c_long;
    pub type rewind = unsafe extern "C" fn(*mut FILE);
    pub type fgetpos = unsafe extern "C" fn(*mut FILE, *mut fpos_t) -> crate::c_int;
    pub type fsetpos = unsafe extern "C" fn(*mut FILE, *const fpos_t) -> crate::c_int;
    pub type setvbuf = unsafe extern "C" fn(*mut FILE, *mut crate::c_char, crate::c_int, usize) -> crate::c_int;
    pub type setbuf = unsafe extern "C" fn(*mut FILE, *mut crate::c_char);
    pub type printf = unsafe extern "C" fn(*const crate::c_char, ...) -> crate::c_int;
    pub type fprintf = unsafe extern "C" fn(*mut FILE, *const crate::c_char, ...) -> crate::c_int;
    pub type sprintf = unsafe extern "C" fn(*mut crate::c_char, *const crate::c_char, ...) -> crate::c_int;
    pub type snprintf = unsafe extern "C" fn(*mut crate::c_char, usize, *const crate::c_char, ...) -> crate::c_int;
    pub type vprintf = unsafe extern "C" fn(*const crate::c_char, *mut __va_list_tag) -> crate::c_int;
    pub type vfprintf = unsafe extern "C" fn(*mut FILE, *const crate::c_char, *mut __va_list_tag) -> crate::c_int;
    pub type vsprintf = unsafe extern "C" fn(*mut crate::c_char, *const crate::c_char, *mut __va_list_tag) -> crate::c_int;
    pub type vsnprintf = unsafe extern "C" fn(*mut crate::c_char, usize, *const crate::c_char, *mut __va_list_tag) -> crate::c_int;
    pub type fscanf = unsafe extern "C" fn(*mut FILE, *const crate::c_char, ...) -> crate::c_int;
    pub type scanf = unsafe extern "C" fn(*const crate::c_char, ...) -> crate::c_int;
    pub type sscanf = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char, ...) -> crate::c_int;
    pub type vfscanf = unsafe extern "C" fn(*mut FILE, *const crate::c_char, *mut __va_list_tag) -> crate::c_int;
    pub type vscanf = unsafe extern "C" fn(*const crate::c_char, *mut __va_list_tag) -> crate::c_int;
    pub type vsscanf = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char, *mut __va_list_tag) -> crate::c_int;
    pub type perror = unsafe extern "C" fn(*const crate::c_char);
    pub type remove = unsafe extern "C" fn(*const crate::c_char) -> crate::c_int;
    pub type rename = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char) -> crate::c_int;
    pub type tmpfile = unsafe extern "C" fn() -> *mut FILE;
    pub type tmpnam = unsafe extern "C" fn(*mut crate::c_char) -> *mut crate::c_char;
    pub type mbrtoc8 = unsafe extern "C" fn(*mut char8_t, *const crate::c_char, usize, *mut mbstate_t) -> usize;
    pub type c8rtomb = unsafe extern "C" fn(*mut crate::c_char, char8_t, *mut mbstate_t) -> usize;
    pub type mbrtoc16 = unsafe extern "C" fn(*mut char16_t, *const crate::c_char, usize, *mut mbstate_t) -> usize;
    pub type c16rtomb = unsafe extern "C" fn(*mut crate::c_char, char16_t, *mut mbstate_t) -> usize;
    pub type mbrtoc32 = unsafe extern "C" fn(*mut char32_t, *const crate::c_char, usize, *mut mbstate_t) -> usize;
    pub type c32rtomb = unsafe extern "C" fn(*mut crate::c_char, char32_t, *mut mbstate_t) -> usize;
    pub type fwprintf = unsafe extern "C" fn(*mut FILE, *const wchar_t, ...) -> crate::c_int;
    pub type fwscanf = unsafe extern "C" fn(*mut FILE, *const wchar_t, ...) -> crate::c_int;
    pub type swprintf = unsafe extern "C" fn(*mut wchar_t, usize, *const wchar_t, ...) -> crate::c_int;
    pub type swscanf = unsafe extern "C" fn(*const wchar_t, *const wchar_t, ...) -> crate::c_int;
    pub type vfwprintf = unsafe extern "C" fn(*mut FILE, *const wchar_t, *mut __va_list_tag) -> crate::c_int;
    pub type vfwscanf = unsafe extern "C" fn(*mut FILE, *const wchar_t, *mut __va_list_tag) -> crate::c_int;
    pub type vswprintf = unsafe extern "C" fn(*mut wchar_t, usize, *const wchar_t, *mut __va_list_tag) -> crate::c_int;
    pub type vswscanf = unsafe extern "C" fn(*const wchar_t, *const wchar_t, *mut __va_list_tag) -> crate::c_int;
    pub type vwprintf = unsafe extern "C" fn(*const wchar_t, *mut __va_list_tag) -> crate::c_int;
    pub type vwscanf = unsafe extern "C" fn(*const wchar_t, *mut __va_list_tag) -> crate::c_int;
    pub type wprintf = unsafe extern "C" fn(*const wchar_t, ...) -> crate::c_int;
    pub type wscanf = unsafe extern "C" fn(*const wchar_t, ...) -> crate::c_int;
    pub type fgetwc = unsafe extern "C" fn(*mut FILE) -> wint_t;
    pub type fgetws = unsafe extern "C" fn(*mut wchar_t, crate::c_int, *mut FILE) -> *mut wchar_t;
    pub type fputwc = unsafe extern "C" fn(wchar_t, *mut FILE) -> wint_t;
    pub type fputws = unsafe extern "C" fn(*const wchar_t, *mut FILE) -> crate::c_int;
    pub type fwide = unsafe extern "C" fn(*mut FILE, crate::c_int) -> crate::c_int;
    pub type getwc = unsafe extern "C" fn(*mut FILE) -> wint_t;
    pub type getwchar = unsafe extern "C" fn() -> wint_t;
    pub type putwc = unsafe extern "C" fn(wchar_t, *mut FILE) -> wint_t;
    pub type putwchar = unsafe extern "C" fn(wchar_t) -> wint_t;
    pub type ungetwc = unsafe extern "C" fn(wint_t, *mut FILE) -> wint_t;
    pub type wcstod = unsafe extern "C" fn(*const wchar_t, *mut *mut wchar_t) -> f64;
    pub type wcstof = unsafe extern "C" fn(*const wchar_t, *mut *mut wchar_t) -> f32;
    pub type wcstol = unsafe extern "C" fn(*const wchar_t, *mut *mut wchar_t, crate::c_int) -> crate::c_long;
    pub type wcstoll = unsafe extern "C" fn(*const wchar_t, *mut *mut wchar_t, crate::c_int) -> crate::c_longlong;
    pub type wcstoul = unsafe extern "C" fn(*const wchar_t, *mut *mut wchar_t, crate::c_int) -> crate::c_ulong;
    pub type wcstoull = unsafe extern "C" fn(*const wchar_t, *mut *mut wchar_t, crate::c_int) -> crate::c_ulonglong;
    pub type wcscpy = unsafe extern "C" fn(*mut wchar_t, *const wchar_t) -> *mut wchar_t;
    pub type wcsncpy = unsafe extern "C" fn(*mut wchar_t, *const wchar_t, usize) -> *mut wchar_t;
    pub type wmemcpy = unsafe extern "C" fn(*mut wchar_t, *const wchar_t, usize) -> *mut wchar_t;
    pub type wmemmove = unsafe extern "C" fn(*mut wchar_t, *const wchar_t, usize) -> *mut wchar_t;
    pub type wcscat = unsafe extern "C" fn(*mut wchar_t, *const wchar_t) -> *mut wchar_t;
    pub type wcsncat = unsafe extern "C" fn(*mut wchar_t, *const wchar_t, usize) -> *mut wchar_t;
    pub type wcscmp = unsafe extern "C" fn(*const wchar_t, *const wchar_t) -> crate::c_int;
    pub type wcscoll = unsafe extern "C" fn(*const wchar_t, *const wchar_t) -> crate::c_int;
    pub type wcsncmp = unsafe extern "C" fn(*const wchar_t, *const wchar_t, usize) -> crate::c_int;
    pub type wcsxfrm = unsafe extern "C" fn(*mut wchar_t, *const wchar_t, usize) -> usize;
    pub type wmemcmp = unsafe extern "C" fn(*const wchar_t, *const wchar_t, usize) -> crate::c_int;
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
    pub type btowc = unsafe extern "C" fn(crate::c_int) -> wint_t;
    pub type wctob = unsafe extern "C" fn(wint_t) -> crate::c_int;
    pub type mbsinit = unsafe extern "C" fn(*const mbstate_t) -> crate::c_int;
    pub type mbrlen = unsafe extern "C" fn(*const crate::c_char, usize, *mut mbstate_t) -> usize;
    pub type mbrtowc = unsafe extern "C" fn(*mut wchar_t, *const crate::c_char, usize, *mut mbstate_t) -> usize;
    pub type wcrtomb = unsafe extern "C" fn(*mut crate::c_char, wchar_t, *mut mbstate_t) -> usize;
    pub type mbsrtowcs = unsafe extern "C" fn(*mut wchar_t, *mut *const crate::c_char, usize, *mut mbstate_t) -> usize;
    pub type wcsrtombs = unsafe extern "C" fn(*mut crate::c_char, *mut *const wchar_t, usize, *mut mbstate_t) -> usize;
    pub type iswalnum = unsafe extern "C" fn(wint_t) -> crate::c_int;
    pub type iswalpha = unsafe extern "C" fn(wint_t) -> crate::c_int;
    pub type iswblank = unsafe extern "C" fn(wint_t) -> crate::c_int;
    pub type iswcntrl = unsafe extern "C" fn(wint_t) -> crate::c_int;
    pub type iswdigit = unsafe extern "C" fn(wint_t) -> crate::c_int;
    pub type iswgraph = unsafe extern "C" fn(wint_t) -> crate::c_int;
    pub type iswlower = unsafe extern "C" fn(wint_t) -> crate::c_int;
    pub type iswprint = unsafe extern "C" fn(wint_t) -> crate::c_int;
    pub type iswpunct = unsafe extern "C" fn(wint_t) -> crate::c_int;
    pub type iswspace = unsafe extern "C" fn(wint_t) -> crate::c_int;
    pub type iswupper = unsafe extern "C" fn(wint_t) -> crate::c_int;
    pub type iswxdigit = unsafe extern "C" fn(wint_t) -> crate::c_int;
    pub type iswctype = unsafe extern "C" fn(wint_t, wctype_t) -> crate::c_int;
    pub type wctype = unsafe extern "C" fn(*const crate::c_char) -> wctype_t;
    pub type towlower = unsafe extern "C" fn(wint_t) -> wint_t;
    pub type towupper = unsafe extern "C" fn(wint_t) -> wint_t;
    pub type towctrans = unsafe extern "C" fn(wint_t, wctrans_t) -> wint_t;
    pub type wctrans = unsafe extern "C" fn(*const crate::c_char) -> wctrans_t;
}
// 結ばない関数（long double は Rust に型が無い）：__iscanonicall, fabsl, ilogbl, ldexpl, logbl, strfroml, strtold, wcstold
