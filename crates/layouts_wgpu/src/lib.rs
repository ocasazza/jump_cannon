pub mod force_directed;
pub mod traits;

pub use force_directed::ForceDirectedGpu;
pub use traits::LayoutAlgorithmGpu;

use wgpu::{Device, Queue};
use wgpu::util::DeviceExt;

/// Initialize WGPU device and queue for layout algorithms.
///
/// This function creates a WGPU instance and adapter suitable for compute operations.
/// It prioritizes performance adapters but falls back to others if needed.
pub async fn init_wgpu() -> Result<(Device, Queue), Box<dyn std::error::Error>> {
    // Create instance
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: wgpu::Backends::all(),
        ..Default::default()
    });

    // Request adapter
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter: false,
        })
        .await
        .unwrap();

    // Request device and queue
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor {
            label: Some("Layout Device"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            memory_hints: wgpu::MemoryHints::default(),
            ..Default::default()
        })
        .await?;

    Ok((device, queue))
}

/// Utility to create a storage buffer with initial data.
pub fn create_storage_buffer<T: bytemuck::Pod>(
    device: &Device,
    label: &str,
    data: &[T],
    usage: wgpu::BufferUsages,
) -> wgpu::Buffer {
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some(label),
        contents: bytemuck::cast_slice(data),
        usage,
    })
}

/// Utility to create an empty storage buffer.
pub fn create_empty_storage_buffer(
    device: &Device,
    label: &str,
    size: u64,
    usage: wgpu::BufferUsages,
) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage,
        mapped_at_creation: false,
    })
}
