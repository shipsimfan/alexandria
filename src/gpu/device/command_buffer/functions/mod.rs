use crate::FunctionSymbol;
use vulkan::{
    VkAllocateCommandBuffers, VkBeginCommandBuffer, VkCmdBeginRendering, VkCmdBindDescriptorSets,
    VkCmdBindIndexBuffer, VkCmdBindPipeline, VkCmdBindVertexBuffers, VkCmdBlitImage,
    VkCmdCopyBuffer, VkCmdCopyBufferToImage, VkCmdDraw, VkCmdDrawIndexed, VkCmdEndRendering,
    VkCmdExecuteCommands, VkCmdPipelineBarrier2, VkCmdPushConstants, VkCmdSetScissor,
    VkCmdSetViewport, VkEndCommandBuffer, VkFreeCommandBuffers,
};

mod debug_utils;

mod get;
mod load;

pub(in crate::gpu::device) use debug_utils::*;

/// The functions that are used by command buffers associated with a device
pub(in crate::gpu::device) struct VulkanCommandBufferFunctions {
    /// The function to allocate command buffers
    pub allocate_command_buffers: FunctionSymbol<VkAllocateCommandBuffers>,

    /// The function to free command buffers
    pub free_command_buffers: FunctionSymbol<VkFreeCommandBuffers>,

    /// Start recording commands into a command buffer
    pub begin_command_buffer: FunctionSymbol<VkBeginCommandBuffer>,

    /// End recording commands into a command buffer
    pub end_command_buffer: FunctionSymbol<VkEndCommandBuffer>,

    /// The function to insert a pipeline barrier into a command buffer
    pub cmd_pipeline_barrier2: FunctionSymbol<VkCmdPipelineBarrier2>,

    /// The function to begin a dynamic rendering pass
    pub cmd_begin_rendering: FunctionSymbol<VkCmdBeginRendering>,

    /// The function to end a dynamic rendering pass
    pub cmd_end_rendering: FunctionSymbol<VkCmdEndRendering>,

    /// The function to bind a graphics or compute pipeline to a command buffer
    pub cmd_bind_pipeline: FunctionSymbol<VkCmdBindPipeline>,

    /// The function to set the viewport for subsequent draw calls in a command buffer
    pub cmd_set_viewport: FunctionSymbol<VkCmdSetViewport>,

    /// The function to set the scissor rectangle for subsequent draw calls in a command buffer
    pub cmd_set_scissor: FunctionSymbol<VkCmdSetScissor>,

    /// The function to draw some vertices in a command buffer
    pub cmd_draw: FunctionSymbol<VkCmdDraw>,

    /// The function to bind vertex buffers to a command buffer
    pub cmd_bind_vertex_buffers: FunctionSymbol<VkCmdBindVertexBuffers>,

    /// The function to copy data from one buffer to another in a command buffer
    pub cmd_copy_buffer: FunctionSymbol<VkCmdCopyBuffer>,

    /// The function to copy data from a buffer to an image in a command buffer
    pub cmd_copy_buffer_to_image: FunctionSymbol<VkCmdCopyBufferToImage>,

    /// The function to bind an index buffer to a command buffer
    pub cmd_bind_index_buffer: FunctionSymbol<VkCmdBindIndexBuffer>,

    /// The function to draw indexed vertices in a command buffer
    pub cmd_draw_indexed: FunctionSymbol<VkCmdDrawIndexed>,

    /// The function to set push constants in a command buffer
    pub cmd_push_constants: FunctionSymbol<VkCmdPushConstants>,

    /// The function to bind descriptor sets to a command buffer
    pub cmd_bind_descriptor_sets: FunctionSymbol<VkCmdBindDescriptorSets>,

    /// The function to blit data from one image to another in a command buffer
    pub cmd_blit_image: FunctionSymbol<VkCmdBlitImage>,

    /// The function to execute secondary command buffers within a primary command buffer
    pub cmd_execute_commands: FunctionSymbol<VkCmdExecuteCommands>,

    /// The debug util functions for a command buffer
    debug_utils: Option<VulkanCommandBufferDebugUtilFunctions>,
}
