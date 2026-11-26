use dioptra::{Vector3i, Vector3u};

use crate::gpu::{VulkanBufferImageCopy, VulkanImageAspectFlags};

impl VulkanBufferImageCopy {
    /// Set the buffer offset
    pub fn set_buffer_offset(&mut self, offset: u64) {
        self.inner.buffer_offset = offset;
    }

    /// Set the buffer row length
    pub fn set_buffer_row_length(&mut self, row_length: u32) {
        self.inner.buffer_row_length = row_length;
    }

    /// Set the buffer image height
    pub fn set_buffer_image_height(&mut self, image_height: u32) {
        self.inner.buffer_image_height = image_height;
    }

    /// Set the image subresource aspect mask
    pub fn set_aspect_mask<A: Into<VulkanImageAspectFlags>>(&mut self, aspect_mask: A) {
        self.inner.image_subresource.aspect_mask = aspect_mask.into();
    }

    /// Set the image subresource mip level
    pub fn set_mip_level(&mut self, mip_level: u32) {
        self.inner.image_subresource.mip_level = mip_level;
    }

    /// Set the image subresource base array layer
    pub fn set_base_array_layer(&mut self, base_array_layer: u32) {
        self.inner.image_subresource.base_array_layer = base_array_layer;
    }

    /// Set the image subresource layer count
    pub fn set_layer_count(&mut self, layer_count: u32) {
        self.inner.image_subresource.layer_count = layer_count;
    }

    /// Set the image offset
    pub fn set_offset<O: Into<Vector3i>>(&mut self, offset: O) {
        self.inner.image_offset = offset.into().into();
    }

    /// Set the image extent
    pub fn set_extent<E: Into<Vector3u>>(&mut self, extent: E) {
        self.inner.image_extent = extent.into().into();
    }
}
