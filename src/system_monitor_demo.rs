// GPUI System Monitoring App Demo (v1)
// Features: CPU usage %, memory usage, update every second
// Teaches: Async data collection, real-time rendering, performance

use gpui::*;
use sysinfo::{System, SystemExt, ProcessorExt};
use std::time::Duration;

struct MonitorState {
    cpu: f32,
    mem_used: u64,
    mem_total: u64,
}

impl MonitorState {
    fn new() -> Self {
        Self { cpu: 0.0, mem_used: 0, mem_total: 0 }
    }
}

fn system_monitor_app(cx: &mut WindowContext) {
    let state = cx.state(|| MonitorState::new());
    let state_handle = state.handle();
    cx.spawn(async move {
        let mut sys = System::new_all();
        loop {
            gpui::timeout(Duration::from_secs(1)).await;
            sys.refresh_cpu();
            sys.refresh_memory();
            let cpu = sys.global_processor_info().cpu_usage();
            let mem_used = sys.used_memory();
            let mem_total = sys.total_memory();
            state_handle.mutate(|s| {
                s.cpu = cpu;
                s.mem_used = mem_used;
                s.mem_total = mem_total;
            });
        }
    });
    cx.column(|cx| {
        cx.text("System Monitor Demo v1").heading();
        cx.text(format!("CPU Usage: {:.1}%", state.cpu));
        cx.text(format!("Memory: {} / {} MB", state.mem_used / 1024, state.mem_total / 1024));
    });
}

pub fn run_system_monitor_demo() {
    App::new().run(system_monitor_app);
}
