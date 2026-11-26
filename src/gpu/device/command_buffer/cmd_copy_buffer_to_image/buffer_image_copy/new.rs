use crate::gpu::{VulkanBufferImageCopy, VulkanImageAspectFlags};
use dioptra::{Vector3i, Vector3u};
use vulkan::{VkBufferImageCopy, VkImageSubresourceLayers};

impl VulkanBufferImageCopy {
    /// Create a new [`VulkanBufferImageCopy`]
    pub fn new<A: Into<VulkanImageAspectFlags>, O: Into<Vector3i>, E: Into<Vector3u>>(
        buffer_offset: u64,
        buffer_row_length: u32,
        buffer_image_height: u32,
        aspect_mask: A,
        mip_level: u32,
        base_array_layer: u32,
        layer_count: u32,
        image_offset: O,
        image_extent: E,
    ) -> VulkanBufferImageCopy {
        VulkanBufferImageCopy {
            inner: VkBufferImageCopy {
                buffer_offset,
                buffer_row_length,
                buffer_image_height,
                image_subresource: VkImageSubresourceLayers {
                    aspect_mask: aspect_mask.into(),
                    mip_level,
                    base_array_layer,
                    layer_count,
                },
                image_offset: image_offset.into().into(),
                image_extent: image_extent.into().into(),
            },
        }
    }
}
