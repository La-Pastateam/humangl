use std::mem::size_of;

// NOTE: From the STD Lib to copy memory of the vertex list to the mapped memory
use std::ptr::copy_nonoverlapping as memcpy;
use std::time::Instant;

use anyhow::{Result, anyhow};
use vulkanalia::prelude::v1_0::*;
use winit::window::Window;

// NOTE: This trait was called `KhrSwapchainExtension` in versions of `vulkanalia` prior to `v0.31.0`.
use vulkanalia::vk::KhrSwapchainExtensionDeviceCommands;

use super::App;
use crate::animation::Animate;
use crate::ui::UiSystem;
use crate::utils::math::{self, Deg, Mat4, Vector3, vec3};
use crate::vulkan::buffer::UniformBufferObject;
use crate::vulkan::sync::MAX_FRAMES_IN_FLIGHT;

// ── Constants ────────────────────────────────────────────────────────────────────

const UP: Vector3 = vec3(0.0, 1.0, 0.0);

// ── Render ────────────────────────────────────────────────────────────────────

impl App {
    /// Renders a frame for our Vulkan app.
    pub unsafe fn render(&mut self, window: &Window) -> Result<()> {
        //TODO: Might be useful when we add or remove a limb
        // if self.new_model {
        //     self.new_model = false;
        //     self.reload_model()?;
        // }

        self.device
            .wait_for_fences(&[self.data.in_flight_fences[self.frame]], true, u64::MAX)?;

        let result = self.device.acquire_next_image_khr(
            self.data.swapchain,
            u64::MAX,
            self.data.image_available_semaphores[self.frame],
            vk::Fence::null(),
        );

        let image_index = match result {
            Ok((image_index, _)) => image_index as usize,
            Err(vk::ErrorCode::OUT_OF_DATE_KHR) => return self.recreate_swapchain(window),
            Err(e) => return Err(anyhow!(e)),
        };

        if !self.data.images_in_flight[image_index].is_null() {
            self.device.wait_for_fences(
                &[self.data.images_in_flight[image_index]],
                true,
                u64::MAX,
            )?;
        }

        self.data.images_in_flight[image_index] = self.data.in_flight_fences[self.frame];

        // Render UI
        let _ = UiSystem::draw_ui(self);

        //Launch the animation
        let now = Instant::now();
        let dt = now.duration_since(self.last_frame).as_secs_f32();
        self.camera
            .add_yaw(Deg((self.camera.angvel().x) * dt.min(0.1)));
        self.camera.decelerate_angvel(1.5, dt);

        self.bodies.get_current_body_mut().update(dt.min(0.1));
        self.last_frame = now;

        self.update_command_buffer(image_index)?;
        self.update_uniform_buffer(image_index)?;

        let wait_semaphores = &[self.data.image_available_semaphores[self.frame]];
        let wait_stages = &[vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT];
        let command_buffers = &[self.data.command_buffers[image_index]];
        let signal_semaphores = &[self.data.render_finished_semaphores[image_index]];
        let submit_info = vk::SubmitInfo::builder()
            .wait_semaphores(wait_semaphores)
            .wait_dst_stage_mask(wait_stages)
            .command_buffers(command_buffers)
            .signal_semaphores(signal_semaphores);

        self.device
            .reset_fences(&[self.data.in_flight_fences[self.frame]])?;
        self.device.queue_submit(
            self.data.graphics_queue,
            &[submit_info],
            self.data.in_flight_fences[self.frame],
        )?;

        let swapchains = &[self.data.swapchain];
        let image_indices = &[image_index as u32];
        let present_info = vk::PresentInfoKHR::builder()
            .wait_semaphores(signal_semaphores)
            .swapchains(swapchains)
            .image_indices(image_indices);

        let result = self
            .device
            .queue_present_khr(self.data.present_queue, &present_info);

        let changed = result == Ok(vk::SuccessCode::SUBOPTIMAL_KHR)
            || result == Err(vk::ErrorCode::OUT_OF_DATE_KHR);

        if changed {
            self.recreate_swapchain(window)?;
        } else if let Err(e) = result {
            return Err(anyhow!(e));
        }

        self.frame = (self.frame + 1) % MAX_FRAMES_IN_FLIGHT;

        Ok(())
    }

    //TODO: Might be useful when we add or remove a limb
    // unsafe fn reload_model(&mut self) -> Result<()> {
    //     self.device.device_wait_idle()?;
    //     self.device.destroy_buffer(self.data.index_buffer, None);
    //     self.device.free_memory(self.data.index_buffer_memory, None);
    //     self.device.destroy_buffer(self.data.vertex_buffer, None);
    //     self.device
    //         .free_memory(self.data.vertex_buffer_memory, None);
    //
    //     self.data.vertices.clear();
    //     self.data.indices.clear();
    //
    //     load_model(&mut self.data)?;
    //     create_vertex_buffer(&self.instance, &self.device, &mut self.data)?;
    //     create_index_buffer(&self.instance, &self.device, &mut self.data)?;
    //
    //     Ok(())
    // }

    unsafe fn update_command_buffer(&mut self, image_index: usize) -> Result<()> {
        let command_pool = self.data.command_pools[image_index];
        self.device
            .reset_command_pool(command_pool, vk::CommandPoolResetFlags::empty())?;

        let command_buffer = self.data.command_buffers[image_index];

        let info = vk::CommandBufferBeginInfo::builder()
            .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);

        self.device.begin_command_buffer(command_buffer, &info)?;

        let render_area = vk::Rect2D::builder()
            .offset(vk::Offset2D::default())
            .extent(self.data.swapchain_extent);

        let color_clear_value = vk::ClearValue {
            color: vk::ClearColorValue {
                float32: [0.0, 0.0, 0.0, 1.0],
            },
        };

        let depth_clear_value = vk::ClearValue {
            depth_stencil: vk::ClearDepthStencilValue {
                depth: 1.0,
                stencil: 0,
            },
        };

        let clear_values = &[color_clear_value, depth_clear_value];
        let info = vk::RenderPassBeginInfo::builder()
            .render_pass(self.data.render_pass)
            .framebuffer(self.data.framebuffers[image_index])
            .render_area(render_area)
            .clear_values(clear_values);

        self.device.cmd_begin_render_pass(
            command_buffer,
            &info,
            vk::SubpassContents::SECONDARY_COMMAND_BUFFERS,
        );

        let skeleton = self.bodies.get_current_body().skeleton();

        let world = skeleton.world_matrices();
        let bone_len = skeleton.bones().len();
        let secondary_command_buffer = (0..bone_len)
            .map(|i| self.update_secondary_command_buffer(image_index, i, &world))
            .collect::<Result<Vec<_>, _>>()?;
        self.device
            .cmd_execute_commands(command_buffer, &secondary_command_buffer[..]);

        let ui_secondary_command_buffer = self.ui_system.update_ui_scnd_cmd_buffer(
            &self.instance,
            &self.device,
            &mut self.data,
            image_index,
            self.frame,
        )?;

        self.device
            .cmd_execute_commands(command_buffer, &[ui_secondary_command_buffer]);

        self.device.cmd_end_render_pass(command_buffer);
        self.device.end_command_buffer(command_buffer)?;

        Ok(())
    }

    unsafe fn update_secondary_command_buffer(
        &mut self,
        image_index: usize,
        model_index: usize,
        world: &[Mat4],
    ) -> Result<vk::CommandBuffer> {
        let command_buffers = &mut self.data.secondary_command_buffers[image_index];
        while model_index >= command_buffers.len() {
            let allocate_info = vk::CommandBufferAllocateInfo::builder()
                .command_pool(self.data.command_pools[image_index])
                .level(vk::CommandBufferLevel::SECONDARY)
                .command_buffer_count(1);

            let command_buffer = self.device.allocate_command_buffers(&allocate_info)?[0];
            command_buffers.push(command_buffer);
        }

        let command_buffer = command_buffers[model_index];

        let inheritance_info = vk::CommandBufferInheritanceInfo::builder()
            .render_pass(self.data.render_pass)
            .subpass(0)
            .framebuffer(self.data.framebuffers[image_index]);

        let info = vk::CommandBufferBeginInfo::builder()
            .flags(vk::CommandBufferUsageFlags::RENDER_PASS_CONTINUE)
            .inheritance_info(&inheritance_info);

        self.device.begin_command_buffer(command_buffer, &info)?;

        self.device.cmd_bind_pipeline(
            command_buffer,
            vk::PipelineBindPoint::GRAPHICS,
            self.data.pipeline,
        );
        self.device
            .cmd_bind_vertex_buffers(command_buffer, 0, &[self.data.vertex_buffer], &[0]);
        self.device.cmd_bind_index_buffer(
            command_buffer,
            self.data.index_buffer,
            0,
            vk::IndexType::UINT32,
        );
        self.device.cmd_bind_descriptor_sets(
            command_buffer,
            vk::PipelineBindPoint::GRAPHICS,
            self.data.pipeline_layout,
            0,
            &[self.data.descriptor_sets[image_index]],
            &[],
        );

        let bone = &self.bodies.get_current_body().skeleton().bones()[model_index];
        let transform = world[model_index]
            * Mat4::from_scale(bone.dimension())
            * Mat4::from_translation(-bone.pivot);

        self.draw(command_buffer, &transform, &bone.color());
        self.device.end_command_buffer(command_buffer)?;

        Ok(command_buffer)
    }

    unsafe fn update_uniform_buffer(&self, image_index: usize) -> Result<()> {
        //TMP!!
        // println!("durée: {}", self.start.elapsed().as_secs_f32());
        // let angle = Deg(20.0 + self.start.elapsed().as_secs_f32() * 45.0);
        // println!("angle: {}", angle.0);
        // let new_x = CENTER.x + 250.0 * Rad::from(angle).0.cos();
        // let new_z = CENTER.z + 250.0 * Rad::from(angle).0.sin();
        // println!("newx = {new_x}")
        //TMP!!
        let camera = &self.camera;
        let view = Mat4::look_at_rh(camera.eye(), camera.target(), UP);

        let correction = Mat4::new(
            1.0,
            0.0,
            0.0,
            0.0,
            0.0,
            -1.0,
            0.0,
            0.0,
            0.0,
            0.0,
            1.0 / 2.0,
            0.0,
            0.0,
            0.0,
            1.0 / 2.0,
            1.0,
        );

        let proj = correction
            * math::perspective(
                Deg(45.0),
                self.data.swapchain_extent.width as f32 / self.data.swapchain_extent.height as f32,
                5.0,
                1000.0,
            );

        let ubo = UniformBufferObject { view, proj };

        let memory = self.device.map_memory(
            self.data.uniform_buffers_memory[image_index],
            0,
            size_of::<UniformBufferObject>() as u64,
            vk::MemoryMapFlags::empty(),
        )?;

        memcpy(&ubo, memory.cast(), 1);

        self.device
            .unmap_memory(self.data.uniform_buffers_memory[image_index]);
        Ok(())
    }
}
