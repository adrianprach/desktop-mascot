#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod core;
mod platform;
mod render;

use std::path::PathBuf;

use glam::{Quat, Vec2, Vec3};
use rune::render::Gpu;

use crate::core::body::Body;
use crate::core::ledges::Rect;
use crate::core::mascot::Mascot;
use crate::core::pose::Mode;
use crate::core::skin::Stance;
use crate::core::stage::SceneStage;
use crate::core::style::{Look, Style};
use crate::render::stage::GpuStage;

fn apply_photo_pose(body: &mut Body) {
    let mut pose = Stance::default();
    let angles = [1.30f32, 0.19, 0.10];
    for i in 0..2 {
        let sign = if i == 0 { -1.0 } else { 1.0 };
        for (k, &a) in angles.iter().enumerate() {
            pose.limbs[k * 2 + i] = Quat::from_axis_angle(Vec3::Z, sign * a);
        }
    }
    body.hold(&pose, true);
}

fn save_portraits(dir: &PathBuf) {
    std::fs::create_dir_all(dir).expect("create pictures dir");
    rune::gpu::register_wgsl_compiler();
    let gpu = Gpu::new(Gpu::instance(), None);
    let (w, h) = (1200u32, 1248u32);
    let mut gpu_stage: Option<GpuStage> = None;
    for look in Look::ALL {
        let mut stage = SceneStage::new(look.style());
        stage.shadow_hidden = true;
        stage.frame(0.08, 1.35);
        let mut mascot = Mascot::new(stage);
        mascot.height = 700.0;
        mascot.chatty = false;
        let area = Rect::new(-32000.0, -30000.0, 9000.0, 1500.0);
        mascot.place(Vec2::new(-28000.0, -30000.0), false);
        let pointer = Vec2::new(mascot.feet.x, -30000.0 + 560.0);
        for _ in 0..30 {
            mascot.tick(1.0 / 30.0, pointer, area);
        }
        for wave in [false, true] {
            if wave {
                mascot.perform(Mode::Wave);
                for _ in 0..30 {
                    mascot.tick(1.0 / 30.0, pointer, area);
                }
            }
            mascot.stage.frame(0.08, 1.35);
            let gs = gpu_stage.get_or_insert_with(|| GpuStage::new(&gpu.device, &gpu.queue, &mut mascot.stage, w, h));
            let rgba = gs.capture_rgba(&gpu.device, &gpu.queue, &mut mascot.stage);
            let out = dir.join(format!("{}-{}.png", if wave { "wave" } else { "stand" }, look.raw()));
            GpuStage::save_png(&out, w, h, &rgba).expect("save portrait png");
        }
    }
    println!("Saved portraits to {} ({}x{})", dir.display(), w, h);
}

#[cfg(windows)]
fn attach_console_if_cli(args: &[String]) {
    if args.len() <= 1 {
        return;
    }
    use windows::Win32::System::Console::{
        ATTACH_PARENT_PROCESS, AttachConsole, GetStdHandle, STD_OUTPUT_HANDLE,
    };
    let has_stdout = unsafe { GetStdHandle(STD_OUTPUT_HANDLE) }
        .map(|h| !h.is_invalid())
        .unwrap_or(false);
    if !has_stdout {
        let _ = unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
    }
}

#[cfg(not(windows))]
fn attach_console_if_cli(_args: &[String]) {}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    attach_console_if_cli(&args);

    if args.iter().any(|a| a == "--version" || a == "-V") {
        let ver = option_env!("OPENWAIFU_VERSION").unwrap_or(env!("CARGO_PKG_VERSION"));
        println!("openwaifu {ver}");
        return;
    }

    if let Some(idx) = args.iter().position(|a| a == "--compare") {
        let out = args
            .get(idx + 1)
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("../.agents/win-noa.png"));
        rune::gpu::register_wgsl_compiler();
        let gpu = Gpu::new(Gpu::instance(), None);
        let mut stage = SceneStage::new(Style::sailor());
        stage.shadow_hidden = true;
        stage.frame(0.04, 1.2);
        if let Some(body) = stage.body_mut() {
            apply_photo_pose(body);
        }
        let (w, h) = (1600u32, 1920u32);
        let rgba = GpuStage::render_stage_to_rgba(&gpu.device, &gpu.queue, &mut stage, w, h);
        GpuStage::save_png(&out, w, h, &rgba).expect("save compare png");
        println!("Saved {} ({}x{})", out.display(), w, h);
        return;
    }

    if let Some(idx) = args.iter().position(|a| a == "--sheet") {
        let dir = args
            .get(idx + 1)
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("../.agents/win-sheet"));
        std::fs::create_dir_all(&dir).expect("create sheet dir");
        let hi = args.iter().any(|a| a == "--hi");
        let (w, h) = if hi { (1300u32, 1600u32) } else { (650u32, 800u32) };
        rune::gpu::register_wgsl_compiler();
        let gpu = Gpu::new(Gpu::instance(), None);
        let mut stage = SceneStage::new(Style::sailor());
        stage.shadow_hidden = true;
        stage.frame(0.06, 1.12);
        let mut gpu_stage = GpuStage::new(&gpu.device, &gpu.queue, &mut stage, w, h);
        for look in Look::ALL {
            let style = if look == Look::Original {
                Style::sailor()
            } else {
                look.style()
            };
            stage.wear(style);
            for (view, turn) in [
                ("front", 0.0f32),
                ("side", -std::f32::consts::FRAC_PI_2),
                ("back", std::f32::consts::PI),
            ] {
                let root = stage.being.root_node();
                stage.being.graph_mut().nodes[root].orientation =
                    Quat::from_axis_angle(Vec3::Y, turn);
                let rgba = gpu_stage.capture_rgba(&gpu.device, &gpu.queue, &mut stage);
                let out = dir.join(format!("{}-{view}.png", look.raw()));
                GpuStage::save_png(&out, w, h, &rgba).expect("save sheet png");
            }
            let root = stage.being.root_node();
            stage.being.graph_mut().nodes[root].orientation = Quat::IDENTITY;
        }
        println!("Saved sheet to {} ({}x{})", dir.display(), w, h);
        return;
    }

    if let Some(idx) = args.iter().position(|a| a == "--cast") {
        let dir = args
            .get(idx + 1)
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("../.agents/win-cast"));
        std::fs::create_dir_all(&dir).expect("create cast dir");
        let (w, h) = (650u32, 800u32);
        rune::gpu::register_wgsl_compiler();
        let gpu = Gpu::new(Gpu::instance(), None);
        let mut stage = SceneStage::new(Look::Original.style());
        stage.shadow_hidden = true;
        stage.frame(0.06, 1.12);
        let mut gpu_stage = GpuStage::new(&gpu.device, &gpu.queue, &mut stage, w, h);
        for look in Look::ALL {
            stage.wear(look.style());
            let rgba = gpu_stage.capture_rgba(&gpu.device, &gpu.queue, &mut stage);
            let out = dir.join(format!("{}.png", look.raw()));
            GpuStage::save_png(&out, w, h, &rgba).expect("save cast png");
        }
        println!("Saved cast to {} ({}x{})", dir.display(), w, h);
        return;
    }

    if let Some(idx) = args.iter().position(|a| a == "--pictures") {
        let dir = args
            .get(idx + 1)
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("openwaifu/portraits"));
        save_portraits(&dir);
        return;
    }

    if let Some(idx) = args.iter().position(|a| a == "--render-svg") {
        let Some(input) = args.get(idx + 1) else {
            eprintln!("usage: --render-svg <in.svg> <out.png> <px>");
            std::process::exit(2);
        };
        let Some(output) = args.get(idx + 2) else {
            eprintln!("usage: --render-svg <in.svg> <out.png> <px>");
            std::process::exit(2);
        };
        let px: u32 = args
            .get(idx + 3)
            .and_then(|s| s.parse().ok())
            .unwrap_or(256);
        let bytes = std::fs::read(input).unwrap_or_else(|e| {
            eprintln!("read {input}: {e}");
            std::process::exit(1);
        });
        let opts = rune::SvgRasterOptions::new(px);
        let (w, h, rgba) = rune::svg_rgba_with_options(&bytes, &opts).unwrap_or_else(|e| {
            eprintln!("rasterize {input}: {e}");
            std::process::exit(1);
        });
        GpuStage::save_png(&PathBuf::from(output), w, h, &rgba).unwrap_or_else(|e| {
            eprintln!("write {output}: {e}");
            std::process::exit(1);
        });
        println!("Rendered {output} ({w}x{h})");
        return;
    }

    if let Some(idx) = args.iter().position(|a| a == "--snap-ui") {
        let which = args.get(idx + 1).map(|s| s.as_str()).unwrap_or("welcome");
        let out = args
            .get(idx + 2)
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(format!("../.agents/win-ui-{which}.png")));
        if let Err(e) = app::windows::render_ui_snapshot(which, &out) {
            eprintln!("snap-ui {which} failed: {e}");
            std::process::exit(1);
        }
        println!("Saved UI snapshot {}", out.display());
        return;
    }

    if let Some(idx) = args.iter().position(|a| a == "--test") {
        let out = args
            .get(idx + 1)
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(".build/moves-original.png"));
        let who = args.get(idx + 2).map(|s| s.as_str()).unwrap_or("original");
        let look = Look::from_raw(who).unwrap_or_else(|| panic!("unknown character: {who}"));
        let code = app::moves_test::run_moves_test(&out, look);
        std::process::exit(code);
    }

    app::floater::run_live();
}
