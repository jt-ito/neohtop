//! GPU readings via NVIDIA's NVML driver library (ported from NeoHtop's gpu/nvidia.rs).
//! Missing counters stay `None` rather than reading as idle. Non-NVIDIA GPUs are not covered yet.

#[derive(Clone, Debug)]
pub struct GpuDevice {
    pub name: String,
    pub utilization: Option<f32>,
    pub mem_used: Option<u64>,
    pub mem_total: Option<u64>,
}

#[cfg(any(windows, target_os = "linux"))]
mod imp {
    use super::GpuDevice;
    use nvml_wrapper::Nvml;
    use std::time::{Duration, Instant};

    #[derive(Default)]
    pub struct Nvidia {
        lib: Option<Nvml>,
        tried: Option<Instant>,
    }

    impl Nvidia {
        pub fn collect(&mut self) -> Vec<GpuDevice> {
            // NVML is loaded at runtime; retry every 30s if the driver is absent.
            if self.lib.is_none() && self.tried.is_none_or(|t| t.elapsed() >= Duration::from_secs(30)) {
                self.tried = Some(Instant::now());
                self.lib = Nvml::init().ok();
            }
            let Some(nvml) = &self.lib else { return vec![] };
            let Ok(count) = nvml.device_count() else {
                self.lib = None;
                return vec![];
            };
            (0..count.min(8))
                .filter_map(|i| {
                    let d = nvml.device_by_index(i).ok()?;
                    let mem = d.memory_info().ok();
                    Some(GpuDevice {
                        name: d.name().unwrap_or_else(|_| "NVIDIA graphics".into()),
                        utilization: d.utilization_rates().ok().map(|r| r.gpu as f32).filter(|v| (0.0..=100.0).contains(v)),
                        mem_used: mem.as_ref().map(|m| m.used),
                        mem_total: mem.as_ref().map(|m| m.total).filter(|v| *v > 0),
                    })
                })
                .collect()
        }
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
mod imp {
    use super::GpuDevice;
    #[derive(Default)]
    pub struct Nvidia;
    impl Nvidia {
        pub fn collect(&mut self) -> Vec<GpuDevice> {
            vec![]
        }
    }
}

pub use imp::Nvidia;
