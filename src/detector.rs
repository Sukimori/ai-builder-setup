use colored::*;
use std::fmt;
use std::fs;
use std::process::Command;
use sysinfo::System;

#[derive(Debug, Clone, PartialEq)]
pub enum Distro {
    Arch,
    Debian, // Covers Ubuntu, Debian, Linux Mint, Pop!_OS
    Fedora, // Covers Fedora, RHEL, CentOS
    Unknown(String),
}

impl fmt::Display for Distro {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Distro::Arch => write!(f, "Arch Linux (pacman)"),
            Distro::Debian => write!(f, "Debian / Ubuntu (apt)"),
            Distro::Fedora => write!(f, "Fedora / RHEL (dnf)"),
            Distro::Unknown(name) => write!(f, "Unknown ({})", name),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum GpuVendor {
    Nvidia,
    Amd,
    NoneOrIntegrated,
}

impl fmt::Display for GpuVendor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GpuVendor::Nvidia => write!(f, "NVIDIA (CUDA supported)"),
            GpuVendor::Amd => write!(f, "AMD (ROCm supported)"),
            GpuVendor::NoneOrIntegrated => write!(f, "CPU / Integrated Graphics"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct SystemSpecs {
    pub distro: Distro,
    pub total_ram_gb: u64,
    pub cpu_cores: usize,
    pub gpu: GpuVendor,
}

impl SystemSpecs {
    /// Gathers Linux distro, RAM, CPU cores, and GPU vendor information.
    pub fn gather() -> Self {
        let distro = detect_distro();
        let (total_ram_gb, cpu_cores) = detect_memory_and_cpu();
        let gpu = detect_gpu();

        Self {
            distro,
            total_ram_gb,
            cpu_cores,
            gpu,
        }
    }

    /// Prints a formatted summary of the detected hardware and OS.
    pub fn display_summary(&self) {
        println!("{}", "--- System & Hardware Audit ---".cyan().bold());
        println!("OS / Distro : {}", self.distro.to_string().green());
        println!("CPU Cores   : {}", self.cpu_cores.to_string().green());
        println!("Total RAM   : {} GB", self.total_ram_gb.to_string().green());
        println!("GPU / Accel : {}\n", self.gpu.to_string().green());
    }

    /// Recommends a local coding LLM tag based on available RAM and GPU.
    pub fn recommended_models(&self) -> Vec<(&'static str, &'static str)> {
        let has_dedicated_gpu = self.gpu != GpuVendor::NoneOrIntegrated;

        if self.total_ram_gb >= 32 || (self.total_ram_gb >= 16 && has_dedicated_gpu) {
            vec![
                ("qwen2.5-coder:14b", "High accuracy coding model (Recommended for your specs)"),
                ("qwen2.5-coder:7b", "Fast & balanced coding model"),
                ("qwen2.5-coder:3b", "Lightweight fallback model"),
            ]
        } else if self.total_ram_gb >= 16 {
            vec![
                ("qwen2.5-coder:7b", "Balanced coding model (Recommended for 16GB RAM)"),
                ("qwen2.5-coder:3b", "Faster response on CPU"),
            ]
        } else {
            vec![
                ("qwen2.5-coder:3b", "Lightweight model (Recommended for < 16GB RAM)"),
                ("qwen2.5-coder:1.5b", "Ultra-lightweight model for low-RAM systems"),
            ]
        }
    }
}

/// Parses `/etc/os-release` to determine the Linux distribution family.
fn detect_distro() -> Distro {
    let Ok(content) = fs::read_to_string("/etc/os-release") else {
        return Distro::Unknown("Unreadable /etc/os-release".to_string());
    };

    let mut id = String::new();
    let mut id_like = String::new();
    let mut pretty_name = String::from("Linux");

    for line in content.lines() {
        if let Some(val) = line.strip_prefix("ID=") {
            id = val.trim_matches('"').to_lowercase();
        } else if let Some(val) = line.strip_prefix("ID_LIKE=") {
            id_like = val.trim_matches('"').to_lowercase();
        } else if let Some(val) = line.strip_prefix("PRETTY_NAME=") {
            pretty_name = val.trim_matches('"').to_string();
        }
    }

    if id == "arch" || id_like.contains("arch") {
        Distro::Arch
    } else if id == "debian"
        || id == "ubuntu"
        || id_like.contains("debian")
        || id_like.contains("ubuntu")
    {
        Distro::Debian
    } else if id == "fedora" || id_like.contains("fedora") || id_like.contains("rhel") {
        Distro::Fedora
    } else {
        Distro::Unknown(pretty_name)
    }
}

/// Uses `sysinfo` to read total RAM (in GiB) and logical CPU core count.
fn detect_memory_and_cpu() -> (u64, usize) {
    let mut sys = System::new_all();
    sys.refresh_memory();
    sys.refresh_cpu_all();

    let total_ram_gb = sys.total_memory() / (1024 * 1024 * 1024);
    let cpu_cores = sys.cpus().len();

    (total_ram_gb, cpu_cores)
}

/// Checks for NVIDIA or AMD GPUs via CLI tools or `lspci` output.
fn detect_gpu() -> GpuVendor {
    // 1. Check NVIDIA via nvidia-smi
    if let Ok(output) = Command::new("nvidia-smi").output() {
        if output.status.success() {
            return GpuVendor::Nvidia;
        }
    }

    // 2. Check AMD ROCm via rocminfo
    if let Ok(output) = Command::new("rocminfo").output() {
        if output.status.success() {
            return GpuVendor::Amd;
        }
    }

    // 3. Fallback: inspect PCI devices using lspci
    if let Ok(output) = Command::new("lspci").output() {
        let stdout = String::from_utf8_lossy(&output.stdout).to_lowercase();
        for line in stdout.lines() {
            if line.contains("vga") || line.contains("3d") || line.contains("display") {
                if line.contains("nvidia") {
                    return GpuVendor::Nvidia;
                }
                if line.contains("amd") || line.contains("radeon") {
                    return GpuVendor::Amd;
                }
            }
        }
    }

    GpuVendor::NoneOrIntegrated
}