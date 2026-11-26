use crate::gpu::{VulkanBuffer, VulkanCommandBuffer, VulkanImage, VulkanImageLayout};

mod buffer_image_copy;

pub use buffer_image_copy::*;

impl VulkanCommandBuffer {
    /// Copy data from a buffer to an image
    pub fn cmd_copy_buffer_to_image(
        &mut self,
        src_buffer: &VulkanBuffer,
        dst_image: &VulkanImage,
        image_layout: VulkanImageLayout,
        regions: &[VulkanBufferImageCopy],
    ) {
        unsafe {
            (self
                .device
                .functions()
                .command_buffer
                .cmd_copy_buffer_to_image)(
                self.handle,
                src_buffer.handle(),
                dst_image.handle(),
                image_layout,
                regions.len() as u32,
                regions.as_ptr().cast(),
            )
        };
    }
}
