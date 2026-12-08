use crate::gpu::VulkanDevice;
use vulkan::VkSemaphore;

mod functions;
mod r#type;

mod drop;
mod get;
mod nameable;
mod new;
mod get_counter_value;

pub use r#type::*;

pub(in crate::gpu::device) use functions::*;

/// Semaphores are a synchronization primitive that can be used to insert a dependency between
/// queue operations or between a queue operation and the host.
pub struct VulkanSemaphore {
    /// The handle to the underlying Vulkan semaphore
    handle: VkSemaphore,

    /// The device this semaphore is associated with
    device: VulkanDevice,
}
