use crate::gpu::VulkanDevice;
use vulkan::VkCommandBuffer;

mod debug_utils_label;
mod functions;

mod begin;
mod cmd_begin_debug_utils_label;
mod cmd_begin_rendering;
mod cmd_bind_descriptor_sets;
mod cmd_bind_index_buffer;
mod cmd_bind_pipeline;
mod cmd_bind_vertex_buffer;
mod cmd_blit_image;
mod cmd_copy_buffer;
mod cmd_copy_buffer_to_image;
mod cmd_draw;
mod cmd_draw_indexed;
mod cmd_end_rendering;
mod cmd_execute_commands;
mod cmd_pipeline_barrier2;
mod cmd_push_constants;
mod cmd_set_scissor;
mod cmd_set_viewport;
mod end;
mod get;
mod nameable;
mod new;

pub(in crate::gpu::device) use functions::*;

pub use begin::*;
pub use cmd_begin_rendering::*;
pub use cmd_blit_image::*;
pub use cmd_copy_buffer::*;
pub use cmd_copy_buffer_to_image::*;
pub use cmd_pipeline_barrier2::*;
pub use debug_utils_label::*;

/// A buffer for recording commands to be submitted to a Vulkan queue
pub struct VulkanCommandBuffer {
    /// The handle to the underlying Vulkan command buffer
    handle: VkCommandBuffer,

    /// The device this queue is on
    device: VulkanDevice,
}
