use crate::gpu::{VulkanBufferImageCopy, VulkanImageAspectFlags};
use dioptra::{Vector3i, Vector3u};

impl VulkanBufferImageCopy {
    /// Get the buffer offset
    pub fn buffer_offset(&self) -> u64 {
        self.inner.buffer_offset
    }

    /// Get the buffer row length
    pub fn buffer_row_length(&self) -> u32 {
        self.inner.buffer_row_length
    }

    /// Get the buffer image height
    pub fn buffer_image_height(&self) -> u32 {
        self.inner.buffer_image_height
    }

    /// Get the image subresource aspect mask
    pub fn aspect_mask(&self) -> VulkanImageAspectFlags {
        self.inner.image_subresource.aspect_mask
    }

    /// Get the image subresource mip level
    pub fn mip_level(&self) -> u32 {
        self.inner.image_subresource.mip_level
    }

    /// Get the image subresource base array layer
    pub fn base_array_layer(&self) -> u32 {
        self.inner.image_subresource.base_array_layer
    }

    /// Get the image subresource layer count
    pub fn layer_count(&self) -> u32 {
        self.inner.image_subresource.layer_count
    }

    /// Get the image offset
    pub fn offset(&self) -> Vector3i {
        self.inner.image_offset.into()
    }

    /// Get the image extent
    pub fn extent(&self) -> Vector3u {
        self.inner.image_extent.into()
    }
}
