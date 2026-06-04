/*
Custom instruction that displays the system usage (CPU Usage, Temperature, Memory assignments, etc).

Accepts flags, specifying what component the viewer wishes to see:
    -c -> CPU only stats
    -m -> Memory only
    -n -> Network stats
    -d -> Disk information
    -s -> General system and user information.
    -t -> Temperature sensors

    By default, all options are displayed.
*/

use sysinfo::{Components, Disks, Networks, System};
use crate::colours::{RED, YELLOW, GREEN, CYAN, RESET, BOLD, DIM, BG_CYAN, WHITE};

// ── Helpers ───────────────────────────────────────────────────────────────────

fn format_bytes(bytes: u64) -> String {
    match bytes {
        b if b >= 1_073_741_824 => format!("{:.1} GB", b as f64 / 1_073_741_824.0),
        b if b >= 1_048_576     => format!("{:.1} MB", b as f64 / 1_048_576.0),
        b if b >= 1_024         => format!("{:.1} KB", b as f64 / 1_024.0),
        b                       => format!("{} B",     b),
    }
}

// Progress bar coloured by usage: green < 60%, yellow < 80%, red >= 80%
fn progress_bar(percent: f32, width: usize) -> String {
    let clamped = percent.clamp(0.0, 100.0);
    let filled  = ((clamped / 100.0) * width as f32) as usize;
    let empty   = width - filled;
    let bar     = format!("[{}{}]", "█".repeat(filled), "░".repeat(empty));
    let colour  = if clamped >= 80.0      { RED }
                  else if clamped >= 60.0 { YELLOW }
                  else                    { GREEN };
    format!("{}{}{}", colour, bar, RESET)
}

fn temp_colour(temp: f32) -> &'static str {
    if temp >= 80.0      { RED }
    else if temp >= 60.0 { YELLOW }
    else                 { GREEN }
}

// Cyan background bar with bold white title
fn section_header(title: &str) -> String {
    format!("\n{}{} {:<42}{}\n", BG_CYAN, WHITE, title, RESET)
}

// ── Section printers ──────────────────────────────────────────────────────────

fn print_system(_sys: &System) -> String {
    let mut out = section_header("SYSTEM");
    out += &format!(
        "  {}Hostname:{} {}\n  {}OS:{}       {} {}\n  {}Kernel:{}   {}\n",
        BOLD, RESET, System::host_name().unwrap_or_else(|| "unknown".into()),
        BOLD, RESET,
        System::name().unwrap_or_else(|| "unknown".into()),
        System::os_version().unwrap_or_default(),
        BOLD, RESET,
        System::kernel_version().unwrap_or_else(|| "unknown".into()),
    );
    out
}

fn print_cpu(sys: &System) -> String {
    let mut out = section_header("CPU");

    if let Some(first) = sys.cpus().first() {
        out += &format!(
            "  {}{}{}  @ {} MHz\n\n",
            BOLD, first.brand(), RESET,
            first.frequency()
        );
    }

    for cpu in sys.cpus() {
        let usage = cpu.cpu_usage();
        out += &format!(
            "  {:<10} {}  {}{:.1}%{}\n",
            cpu.name(),
            progress_bar(usage, 20),
            BOLD, usage, RESET
        );
    }
    out
}

fn print_memory(sys: &System) -> String {
    let mut out = section_header("MEMORY");

    let ram_used   = sys.used_memory();
    let ram_total  = sys.total_memory();
    let swap_used  = sys.used_swap();
    let swap_total = sys.total_swap();

    let ram_pct  = if ram_total  > 0 { ram_used  as f32 / ram_total  as f32 * 100.0 } else { 0.0 };
    let swap_pct = if swap_total > 0 { swap_used as f32 / swap_total as f32 * 100.0 } else { 0.0 };

    out += &format!(
        "  {:<6} {}  {}{:.1}%{}  {} / {}\n",
        "RAM", progress_bar(ram_pct, 20),
        BOLD, ram_pct, RESET,
        format_bytes(ram_used), format_bytes(ram_total)
    );
    out += &format!(
        "  {:<6} {}  {}{:.1}%{}  {} / {}\n",
        "Swap", progress_bar(swap_pct, 20),
        BOLD, swap_pct, RESET,
        format_bytes(swap_used), format_bytes(swap_total)
    );
    out
}

fn print_temperatures() -> String {
    let components = Components::new_with_refreshed_list();
    if components.iter().count() == 0 {
        return format!(
            "{}  {}No sensor data available.{}\n",
            section_header("TEMPERATURE"), DIM, RESET
        );
    }

    let mut out = section_header("TEMPERATURE");
    for component in &components {
        let Some(temp) = component.temperature() else { continue };
        let colour = temp_colour(temp);
        let status = if temp >= 80.0 {
            format!("{}[CRIT]{}", RED, RESET)
        } else if temp >= 60.0 {
            format!("{}[WARN]{}", YELLOW, RESET)
        } else {
            format!("{}[OK]  {}", GREEN, RESET)
        };

        out += &format!(
            "  {:<24} {}{:.0}°C{}  {}\n",
            component.label(),
            colour, temp, RESET,
            status
        );
    }
    out
}

fn print_disks() -> String {
    let disks = Disks::new_with_refreshed_list();
    let mut out = section_header("DISKS");

    for disk in &disks {
        let total     = disk.total_space();
        let available = disk.available_space();
        let used      = total.saturating_sub(available);
        let pct       = if total > 0 { used as f32 / total as f32 * 100.0 } else { 0.0 };

        out += &format!(
            "  {}{}{}  {:?}  {}  {} / {}  {}{:.0}%{}\n",
            CYAN, disk.mount_point().to_string_lossy(), RESET,
            disk.kind(),
            disk.file_system().to_string_lossy(),
            format_bytes(used), format_bytes(total),
            DIM, pct, RESET
        );
        out += &format!("  {}\n", progress_bar(pct, 40));
    }
    out
}

fn print_network() -> String {
    let networks = Networks::new_with_refreshed_list();
    let mut out  = section_header("NETWORK");

    for (name, data) in &networks {
        if name == "lo" || name.starts_with("Loopback") {
            continue;
        }

        let ips: Vec<String> = data.ip_networks()
            .iter()
            .map(|ip| ip.addr.to_string())
            .collect();
        let ip_str = if ips.is_empty() { "(no IP)".to_string() } else { ips.join(", ") };

        out += &format!(
            "  {}{:<16}{}  {}↓ {:<12}{}  {}↑ {:<12}{}  {}{}{}\n",
            CYAN, name, RESET,
            GREEN,  format_bytes(data.total_received()),    RESET,
            YELLOW, format_bytes(data.total_transmitted()), RESET,
            DIM, ip_str, RESET
        );
    }
    out
}

// ── Entry point ───────────────────────────────────────────────────────────────

pub fn builtin_sysinfo(args: &[&str]) -> String {

    let mut show_cpu    = false;
    let mut show_mem    = false;
    let mut show_net    = false;
    let mut show_disk   = false;
    let mut show_system = false;
    let mut show_temps  = false;
    let mut any_flag    = false;

    for arg in args.iter() {
        if arg.starts_with('-') && arg.len() > 1 {
            for ch in arg[1..].chars() {
                match ch {
                    'c' => { show_cpu    = true; any_flag = true; },
                    'm' => { show_mem    = true; any_flag = true; },
                    'n' => { show_net    = true; any_flag = true; },
                    'd' => { show_disk   = true; any_flag = true; },
                    's' => { show_system = true; any_flag = true; },
                    't' => { show_temps  = true; any_flag = true; },
                    _   => {},
                }
            }
        }
    }

    if !any_flag {
        show_cpu    = true;
        show_mem    = true;
        show_net    = true;
        show_disk   = true;
        show_system = true;
        show_temps  = true;
    }

    let mut sys = System::new_all();
    sys.refresh_all();
    std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
    sys.refresh_cpu_usage();

    let hostname = System::host_name().unwrap_or_else(|| "rustbucket".into());
    let mut output = format!(
        "\n{}{} ▓ RUSTBUCKET SYSINFO  —  {} ▓{}\n",
        BG_CYAN, WHITE, hostname.to_uppercase(), RESET
    );

    if show_system { output += &print_system(&sys);    }
    if show_cpu    { output += &print_cpu(&sys);       }
    if show_mem    { output += &print_memory(&sys);    }
    if show_disk   { output += &print_disks();         }
    if show_net    { output += &print_network();       }
    if show_temps  { output += &print_temperatures();  }

    output += "\n";
    output
}
