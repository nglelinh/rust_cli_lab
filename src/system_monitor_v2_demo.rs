// GPUI System Monitoring App Demo (v2)
// Features: CPU/memory usage, live charts, process list (top CPU users)
// Teaches: Real-time charting, process data, async updates

use gpui::*;
use sysinfo::{System, SystemExt, ProcessorExt, ProcessExt};
use std::time::Duration;

const HISTORY_LEN: usize = 60;

struct MonitorV2State {
    cpu: f32,
    mem_used: u64,
    mem_total: u64,
    cpu_history: Vec<f32>,
    mem_history: Vec<f32>,
    top_processes: Vec<(String, f32)>,
}

impl MonitorV2State {
    fn new() -> Self {
        Self {
            cpu: 0.0,
            mem_used: 0,
            mem_total: 0,
            cpu_history: vec![0.0; HISTORY_LEN],
            mem_history: vec![0.0; HISTORY_LEN],
            top_processes: vec![],
        }
    }
}

fn system_monitor_v2_app(cx: &mut WindowContext) {
    let state = cx.state(|| MonitorV2State::new());
    let state_handle = state.handle();
    cx.spawn(async move {
        let mut sys = System::new_all();
        loop {
            gpui::timeout(Duration::from_secs(1)).await;
            sys.refresh_cpu();
            sys.refresh_memory();
            sys.refresh_processes();
            let cpu = sys.global_processor_info().cpu_usage();
            let mem_used = sys.used_memory();
            let mem_total = sys.total_memory();
            let mem_percent = if mem_total > 0 { mem_used as f32 / mem_total as f32 * 100.0 } else { 0.0 };
            let mut cpu_history = state_handle.get().cpu_history.clone();
            let mut mem_history = state_handle.get().mem_history.clone();
            cpu_history.push(cpu);
            mem_history.push(mem_percent);
            if cpu_history.len() > HISTORY_LEN { cpu_history.remove(0); }
            if mem_history.len() > HISTORY_LEN { mem_history.remove(0); }
            // Top 5 CPU processes
            let mut procs: Vec<_> = sys.processes().values().map(|p| (p.name().to_string(), p.cpu_usage())).collect();
            procs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
            let top_processes = procs.into_iter().take(5).collect();
            state_handle.mutate(|s| {
                s.cpu = cpu;
                s.mem_used = mem_used;
                s.mem_total = mem_total;
                s.cpu_history = cpu_history;
                s.mem_history = mem_history;
                s.top_processes = top_processes;
            });
        }
    });
    cx.column(|cx| {
        cx.text("System Monitor Demo v2").heading();
        cx.text(format!("CPU Usage: {:.1}%", state.cpu));
        cx.text(format!("Memory: {} / {} MB", state.mem_used / 1024, state.mem_total / 1024));
        cx.text("CPU Usage (last 60s):");
        render_chart(cx, &state.cpu_history, 100.0, "orange");
        cx.text("Memory Usage (last 60s):");
        render_chart(cx, &state.mem_history, 100.0, "teal");
        cx.text("Top CPU Processes:");
        for (name, cpu) in &state.top_processes {
            cx.text(format!("{:<20} {:>5.1}%", name, cpu));
        }
    });
}

fn render_chart(cx: &mut WindowContext, data: &[f32], max: f32, color: &str) {
    let w = 240.0;
    let h = 60.0;
    cx.boxed(|cx| {
        cx.size(w, h);
        let n = data.len();
        for i in 1..n {
            let x0 = (i as f32 - 1.0) * w / n as f32;
            let y0 = h - (data[i - 1] / max * h);
            let x1 = (i as f32) * w / n as f32;
            let y1 = h - (data[i] / max * h);
            cx.line((x0, y0), (x1, y1)).color(color);
        }
    });
}

pub fn run_system_monitor_v2_demo() {
    App::new().run(system_monitor_v2_app);
}
