use vulkan::VkBufferImageCopy;

mod get;
mod new;
mod set;

/// The description of a region of a buffer to copy to an image
#[repr(transparent)]
pub struct VulkanBufferImageCopy {
    /// The inner Vulkan structure representing the buffer copy region
    inner: VkBufferImageCopy,
}
