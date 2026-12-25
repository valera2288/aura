use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hardware {
    pub gpu: Option<String>,
    vram_bytes: Option<usize>,
    ram_bytes: Option<u64>,
    display_width: Option<u32>,
    display_height: Option<u32>,
    logical_cores: usize,
    os: String,
}

#[cfg(windows)]
pub fn detect() -> Hardware {
    use windows::{
        Wdk::System::SystemServices::RtlGetVersion,
        Win32::{
            Graphics::Dxgi::{
                CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE,
                DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE, IDXGIAdapter1, IDXGIFactory1, IDXGIFactory6,
            },
            System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX, OSVERSIONINFOW},
        },
        core::Interface,
    };

    let mut version = OSVERSIONINFOW {
        dwOSVersionInfoSize: std::mem::size_of::<OSVERSIONINFOW>() as u32,
        ..Default::default()
    };
    // DXGI fills the adapter descriptor and ntdll fills the sized version structure.
    let adapter = unsafe {
        CreateDXGIFactory1::<IDXGIFactory1>()
            .ok()
            .and_then(|factory| {
                let preferred = factory.cast::<IDXGIFactory6>().ok();
                (0..)
                    .map_while(|index| {
                        preferred
                            .as_ref()
                            .map_or_else(
                                || factory.EnumAdapters1(index),
                                |factory| {
                                    factory.EnumAdapterByGpuPreference::<IDXGIAdapter1>(
                                        index,
                                        DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE,
                                    )
                                },
                            )
                            .ok()
                    })
                    .filter_map(|adapter| {
                        let desc = adapter.GetDesc1().ok()?;
                        Some((adapter, desc))
                    })
                    .find(|(_, desc)| desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 == 0)
            })
    };
    let (display_width, display_height) = adapter
        .as_ref()
        .and_then(|(ad, _)| {
            // SAFETY: EnumOutputs(0) consulta el monitor principal sin usar Direct3D12.
            let desc = unsafe { ad.EnumOutputs(0).ok()?.GetDesc().ok()? };
            let r = desc.DesktopCoordinates;
            (r.right > r.left && r.bottom > r.top)
                .then_some(((r.right - r.left) as u32, (r.bottom - r.top) as u32))
        })
        .map_or((None, None), |(w, h)| (Some(w), Some(h)));
    let mut mem = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: estructura MEMORYSTATUSEX con dwLength inicializado.
    let ram_bytes = unsafe { GlobalMemoryStatusEx(&mut mem).is_ok() }.then_some(mem.ullTotalPhys);
    let desc = adapter.map(|(_, d)| d);
    let os = if unsafe { RtlGetVersion(&mut version) }.is_ok() {
        let name = if version.dwBuildNumber >= 22000 {
            "Windows 11"
        } else {
            "Windows"
        };
        format!(
            "{name} · {}.{}.{}",
            version.dwMajorVersion, version.dwMinorVersion, version.dwBuildNumber
        )
    } else {
        "Windows".into()
    };
    Hardware {
        gpu: desc.as_ref().map(|desc| {
            String::from_utf16_lossy(&desc.Description)
                .trim_end_matches('\0')
                .to_owned()
        }),
        vram_bytes: desc.map(|desc| desc.DedicatedVideoMemory),
        ram_bytes,
        display_width,
        display_height,
        logical_cores: std::thread::available_parallelism().map_or(1, usize::from),
        os,
    }
}

#[cfg(not(windows))]
pub fn detect() -> Hardware {
    Hardware {
        gpu: None,
        vram_bytes: None,
        ram_bytes: None,
        display_width: None,
        display_height: None,
        logical_cores: std::thread::available_parallelism().map_or(1, usize::from),
        os: std::env::consts::OS.to_owned(),
    }
}
