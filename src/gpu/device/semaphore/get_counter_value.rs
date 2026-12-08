use crate::{Error, Result, gpu::VulkanSemaphore};
use vulkan::try_vulkan;

impl VulkanSemaphore {
    /// Retrieves the current counter value of the semaphore
    pub fn get_counter_value(&self) -> Result<u64> {
        let mut value = 0;
        try_vulkan!((self
            .device
            .functions()
            .semaphore
            .get_semaphore_counter_value)(
            self.device.handle(),
            self.handle,
            &mut value
        ))
        .map(|_| value)
        .map_err(|error| Error::new_with("unable to get a semaphore counter value", error))
    }
}
