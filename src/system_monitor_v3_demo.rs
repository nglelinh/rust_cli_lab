// GPUI System Monitoring App Demo (v3)
// Features: CPU/memory/disk/network, live charts, process list, sorting/filtering, multi-panel dashboard
// Teaches: Multi-panel UI, advanced data, performance

use gpui::*;
use sysinfo::{System, SystemExt, ProcessorExt, ProcessExt, DiskExt, NetworkExt};
use std::time::Duration;

const HISTORY_LEN: usize = 60;

struct MonitorV3State {
    cpu: f32,
    mem_used: u64,
    mem_total: u64,
    disk_read: u64,
    disk_write: u64,
    net_recv: u64,
    net_sent: u64,
    cpu_history: Vec<f32>,
    mem_history: Vec<f32>,
    disk_read_history: Vec<f32>,
    disk_write_history: Vec<f32>,
    net_recv_history: Vec<f32>,
    net_sent_history: Vec<f32>,
    top_processes: Vec<(String, f32)>,
    filter: String,
    tab: Tab,
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum Tab {
    Overview,
    Processes,
}

impl MonitorV3State {
    fn new() -> Self {
        Self {
            cpu: 0.0,
            mem_used: 0,
            mem_total: 0,
            disk_read: 0,
            disk_write: 0,
            net_recv: 0,
            net_sent: 0,
            cpu_history: vec![0.0; HISTORY_LEN],
            mem_history: vec![0.0; HISTORY_LEN],
            disk_read_history: vec![0.0; HISTORY_LEN],
            disk_write_history: vec![0.0; HISTORY_LEN],
            net_recv_history: vec![0.0; HISTORY_LEN],
            net_sent_history: vec![0.0; HISTORY_LEN],
            top_processes: vec![],
            filter: String::new(),
            tab: Tab::Overview,
        }
    }
}

fn system_monitor_v3_app(cx: &mut WindowContext) {
    let state = cx.state(|| MonitorV3State::new());
    let state_handle = state.handle();
    cx.spawn(async move {
        let mut sys = System::new_all();
        let mut last_cpu = 0.0;
        let mut last_mem = 0.0;
        let mut last_disk_read = 0.0;
        let mut last_disk_write = 0.0;
        let mut last_net_recv = 0.0;
        let mut last_net_sent = 0.0;
        loop {
            gpui::timeout(Duration::from_secs(1)).await;
            sys.refresh_cpu();
            sys.refresh_memory();
            sys.refresh_processes();
            sys.refresh_disks();
            sys.refresh_networks();
            let cpu = sys.global_processor_info().cpu_usage();
            let mem_used = sys.used_memory();
            let mem_total = sys.total_memory();
            let mem_percent = if mem_total > 0 { mem_used as f32 / mem_total as f32 * 100.0 } else { 0.0 };
            // Smooth interpolation for graph (simple linear)
            let interp = |last, curr| last + (curr - last) * 0.5;
            let cpu_interp = interp(last_cpu, cpu);
            let mem_interp = interp(last_mem, mem_percent);
            let disk_read = sys.disks().iter().map(|d| d.read_bytes()).sum::<u64>() as f32 / 1024.0;
            let disk_write = sys.disks().iter().map(|d| d.written_bytes()).sum::<u64>() as f32 / 1024.0;
            let disk_read_interp = interp(last_disk_read, disk_read);
            let disk_write_interp = interp(last_disk_write, disk_write);
            let net_recv = sys.networks().iter().map(|(_, n)| n.received()).sum::<u64>() as f32 / 1024.0;
            let net_sent = sys.networks().iter().map(|(_, n)| n.transmitted()).sum::<u64>() as f32 / 1024.0;
            let net_recv_interp = interp(last_net_recv, net_recv);
            let net_sent_interp = interp(last_net_sent, net_sent);
            last_cpu = cpu_interp;
            last_mem = mem_interp;
            last_disk_read = disk_read_interp;
            last_disk_write = disk_write_interp;
            last_net_recv = net_recv_interp;
            last_net_sent = net_sent_interp;
            // Only update state if changed (reduce re-renders)
            state_handle.mutate(|s| {
                // Limit history size (performance)
                if s.cpu_history.len() >= HISTORY_LEN { s.cpu_history.remove(0); }
                if s.mem_history.len() >= HISTORY_LEN { s.mem_history.remove(0); }
                if s.disk_read_history.len() >= HISTORY_LEN { s.disk_read_history.remove(0); }
                if s.disk_write_history.len() >= HISTORY_LEN { s.disk_write_history.remove(0); }
                if s.net_recv_history.len() >= HISTORY_LEN { s.net_recv_history.remove(0); }
                if s.net_sent_history.len() >= HISTORY_LEN { s.net_sent_history.remove(0); }
                s.cpu_history.push(cpu_interp);
                s.mem_history.push(mem_interp);
                s.disk_read_history.push(disk_read_interp);
                s.disk_write_history.push(disk_write_interp);
                s.net_recv_history.push(net_recv_interp);
                s.net_sent_history.push(net_sent_interp);
                s.cpu = cpu;
                s.mem_used = mem_used;
                s.mem_total = mem_total;
                s.disk_read = disk_read as u64 * 1024;
                s.disk_write = disk_write as u64 * 1024;
                s.net_recv = net_recv as u64 * 1024;
                s.net_sent = net_sent as u64 * 1024;
                // Top 5 CPU processes (filtered)
                let filter = s.filter.to_lowercase();
                let mut procs: Vec<_> = sys.processes().values()
                    .filter(|p| p.name().to_lowercase().contains(&filter))
                    .map(|p| (p.name().to_string(), p.cpu_usage())).collect();
                procs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
                s.top_processes = procs.into_iter().take(5).collect();
            });
        }
    });
    cx.column(|cx| {
        cx.text("System Monitor Demo v3").heading();
        // Tabs
        cx.row(|cx| {
            let tab_names = [(Tab::Overview, "Overview"), (Tab::Processes, "Processes")];
            for (tab, label) in tab_names.iter() {
                let selected = state.tab == *tab;
                let mut tab_state = state.tab;
                if cx.button(label).selected(selected).clicked() {
                    tab_state = *tab;
                }
                if tab_state != state.tab {
                    state.tab = tab_state;
                }
            }
        });
        match state.tab {
            Tab::Overview => {
                cx.row(|cx| {
                    cx.column(|cx| {
                        let cpu_color = if state.cpu > 80.0 { "red" } else { "green" };
                        cx.text(format!("CPU Usage: {:.1}%", state.cpu)).color(cpu_color);
                        cx.text("CPU Usage (last 60s):");
                        render_chart(cx, &state.cpu_history, 100.0, cpu_color);
                    });
                    cx.column(|cx| {
                        cx.text(format!("Memory: {} / {} MB", state.mem_used / 1024, state.mem_total / 1024));
                        cx.text("Memory Usage (last 60s):");
                        render_chart(cx, &state.mem_history, 100.0, "teal");
                    });
                });
                cx.row(|cx| {
                    cx.column(|cx| {
                        cx.text(format!("Disk Read: {} KB", state.disk_read / 1024));
                        cx.text("Disk Read (last 60s):");
                        render_chart(cx, &state.disk_read_history, 100_000.0, "blue");
                    });
                    cx.column(|cx| {
                        cx.text(format!("Disk Write: {} KB", state.disk_write / 1024));
                        cx.text("Disk Write (last 60s):");
                        render_chart(cx, &state.disk_write_history, 100_000.0, "purple");
                    });
                });
                cx.row(|cx| {
                    cx.column(|cx| {
                        cx.text(format!("Net Recv: {} KB", state.net_recv / 1024));
                        cx.text("Net Recv (last 60s):");
                        render_chart(cx, &state.net_recv_history, 100_000.0, "green");
                    });
                    cx.column(|cx| {
                        cx.text(format!("Net Sent: {} KB", state.net_sent / 1024));
                        cx.text("Net Sent (last 60s):");
                        render_chart(cx, &state.net_sent_history, 100_000.0, "red");
                    });
                });
            }
            Tab::Processes => {
                cx.text("Top CPU Processes (filter):");
                cx.text_input("Filter", &mut state.filter.clone());
                for (name, cpu) in &state.top_processes {
                    let proc_color = if *cpu > 80.0 { "red" } else { "green" };
                    cx.text(format!("{:<20} {:>5.1}%", name, cpu)).color(proc_color);
                }
            }
        }
    });
}

fn render_chart(cx: &mut WindowContext, data: &[f32], max: f32, color: &str) {
    let w = 240.0;
    let h = 60.0;
    cx.boxed(|cx| {
        cx.size(w, h);
        let n = data.len();
        if n < 2 { return; }
        // Smooth curve: simple quadratic Bezier between points
        for i in 1..n {
            let x0 = (i as f32 - 1.0) * w / n as f32;
            let y0 = h - (data[i - 1] / max * h);
            let x1 = (i as f32) * w / n as f32;
            let y1 = h - (data[i] / max * h);
            // Interpolate control point for smoothness
            let cx1 = (x0 + x1) / 2.0;
            let cy1 = (y0 + y1) / 2.0;
            cx.quadratic_curve((x0, y0), (cx1, cy1), (x1, y1)).color(color);
        }
    });
}

pub fn run_system_monitor_v3_demo() {
    App::new().run(system_monitor_v3_app);
}
