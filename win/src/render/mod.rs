pub mod compositor;
pub mod shaders;
pub mod stage;

#[cfg(test)]
mod tests {
    use rune::render::{Gpu, OFFSCREEN_FORMAT, Offscreen, Renderer};
    use rune::compose::{Compositor, Frame};
    use rune::{Color, Env, Runtime, col, el, text};

    use crate::core::stage::SceneStage;
    use crate::core::style::{Look, Style};
    use crate::render::compositor::{MASCOT_SLOT, MascotCompositor, MascotHost};
    use crate::render::stage::GpuStage;

    struct TestState {
        stage: SceneStage,
    }

    impl MascotHost for TestState {
        fn stage_mut(&mut self) -> &mut SceneStage {
            &mut self.stage
        }
        fn camera_frame(&self) -> (f32, f32) {
            (0.04, 1.2)
        }
    }

    fn test_view(_: &TestState, _: &mut rune::Cx<TestState>) -> rune::El {
        el().w_full()
            .h_full()
            .child(rune::effect(MASCOT_SLOT).key("mascot").w_full().h_full())
            .child(
                col()
                    .absolute(80.0, 20.0)
                    .px(12.0)
                    .py(6.0)
                    .radius(10.0)
                    .fill(Color { r: 1.0, g: 0.99, b: 0.97, a: 1.0 })
                    .child(text("...Hi.").color(Color { r: 0.2, g: 0.17, b: 0.2, a: 1.0 })),
            )
    }

    #[test]
    fn renders_sailor_noa_offscreen_and_through_rune_compositor() {
        rune::gpu::register_wgsl_compiler();
        let gpu = Gpu::new(Gpu::instance(), None);
        let mut stage = SceneStage::new(Style::sailor());
        stage.frame(0.04, 1.2);
        let (w, h) = (320u32, 384u32);
        let rgba = GpuStage::render_stage_to_rgba(&gpu.device, &gpu.queue, &mut stage, w, h);
        assert_eq!(rgba.len(), (w * h * 4) as usize);

        // Background corner must be transparent
        assert_eq!(rgba[3], 0, "top-left pixel should be transparent");
        let opaque = rgba.chunks_exact(4).filter(|p| p[3] > 200).count();
        assert!(opaque > 5000, "expected substantial character silhouette, got {opaque} opaque px");

        // Distinct outline dark pixels + skin + red collar
        let dark_ink = rgba.chunks_exact(4).filter(|p| p[3] > 200 && p[0] < 35 && p[1] < 30 && p[2] < 35).count();
        let red_collar = rgba
            .chunks_exact(4)
            .filter(|p| {
                p[3] > 200
                    && p[0] > 100
                    && p[0] > p[1].saturating_add(40)
                    && p[0] > p[2].saturating_add(35)
            })
            .count();
        assert!(dark_ink > 200, "expected dark outline pixels, got {dark_ink}");
        assert!(red_collar > 100, "expected red sailor collar pixels, got {red_collar}");

        // Now verify full Rune Runtime + Compositor + Offscreen integration
        let mut rt = Runtime::new(
            TestState { stage },
            test_view,
            (w as f32, h as f32),
            Env { system_dark: false, scale: 1.0 },
        );
        let mut ui = Renderer::new(&gpu.device, OFFSCREEN_FORMAT);
        ui.attach_text(&mut rt.text.atlas);
        let off = Offscreen::new(&gpu.device, w, h);
        let mut comp = MascotCompositor::default();

        rt.frame(0.0);
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        let mut frame = Frame {
            device: &gpu.device,
            queue: &gpu.queue,
            encoder: &mut encoder,
            target: &off.view,
            format: OFFSCREEN_FORMAT,
            size: (off.width, off.height),
            dt: 0.0,
            update_ms: 0.0,
            rt: &mut rt,
            ui: &mut ui,
        };
        comp.render(&mut frame);
        off.copy(&mut encoder);
        ui.submit(&gpu.queue, encoder);
        let out = off.read(&gpu.device);
        let comp_opaque = out.chunks_exact(4).filter(|p| p[3] > 200).count();
        assert!(comp_opaque > 5000, "composited frame should draw mascot + bubble, got {comp_opaque} opaque px");
    }

    #[test]
    fn renders_bram_and_chair_and_switching_cleanly() {
        rune::gpu::register_wgsl_compiler();
        let gpu = Gpu::new(Gpu::instance(), None);
        let mut stage = SceneStage::new(Look::Bram.style());
        stage.frame(0.06, 1.12);
        let (w, h) = (260u32, 320u32);
        let mut gpu_stage = GpuStage::new(&gpu.device, &gpu.queue, &mut stage, w, h);
        let bram_rgba = gpu_stage.capture_rgba(&gpu.device, &gpu.queue, &mut stage);
        let bram_opaque = bram_rgba.chunks_exact(4).filter(|p| p[3] > 200).count();
        assert!(bram_opaque > 4000, "expected Bram silhouette, got {bram_opaque}");

        // Switch to a person + show chair
        stage.wear(Look::Kaelen.style());
        stage.chair.place(1.0, 0.0, 0.0, stage.being.size());
        let kaelen_rgba = gpu_stage.capture_rgba(&gpu.device, &gpu.queue, &mut stage);
        let kaelen_opaque = kaelen_rgba.chunks_exact(4).filter(|p| p[3] > 200).count();
        assert!(kaelen_opaque > 4000, "expected Kaelen + chair silhouette, got {kaelen_opaque}");
    }
}
