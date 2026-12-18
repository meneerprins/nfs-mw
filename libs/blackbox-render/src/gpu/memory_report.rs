//! What the device's GPU memory allocator holds, for the health history and leak checks.

use blackbox_gfx::GpuMemoryReport;

use super::Renderer;

/// How many allocation labels a report names.
const LARGEST: usize = 12;

impl Renderer {
    /// The allocator's totals and its biggest allocation labels; `None` where the API keeps no report.
    pub fn memory_report(&self) -> Option<GpuMemoryReport> {
        let report = self.device.generate_allocator_report()?;
        let largest = GpuMemoryReport::group(report.allocations.iter().map(|a| (a.name.as_str(), a.size)), LARGEST);
        Some(GpuMemoryReport {
            allocated_bytes: report.total_allocated_bytes,
            reserved_bytes: report.total_reserved_bytes,
            blocks: report.blocks.len(),
            allocations: report.allocations.len(),
            largest,
        })
    }
}
