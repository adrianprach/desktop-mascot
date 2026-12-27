//! The README demo. She walks across the desktop uncovering the title, shows what she can do, tries on hair and
//! clothes, and brings her friends. All footage is filmed from the app by `record/record.sh`.
use fframes::{
    AudioMap, Clip, Color, Duration, FFramesContext, Frame, Scene, Scenes, Shader, ShaderUniforms,
    Svgr, Transform, Video, animation::{Easing, KeyFramesAnimation}, include_media_dir, timeline,
};

include_media_dir!(pub struct DemoMedia, "media");

pub const WIDTH: usize = 1920;
pub const HEIGHT: usize = 1080;
const FACE: &str = "Noto Sans";
const MIST: &str = "#c9d3db";
const INK: &str = "#23222b";
const WINE: &str = "#8e1f2e";
const CREAM: &str = "#f6eee1";

/// Footage with its outline applied.
#[derive(Debug)]
struct Film {
    clip: Clip<'static>,
    matte: Shader,
    size: (f32, f32),
}
impl Film {
    fn new(file: &'static str, seconds: std::ops::Range<f64>, width: f32) -> Self {
        Self { clip: Clip::new(file, seconds), matte: Shader::sksl(include_str!("matte.sksl")), size: (width, 1920.0) }
    }
    fn draw<'a>(&'a self, frame: &Frame, ctx: &FFramesContext<'a, '_>, x: f32, y: f32) -> Svgr<'a> {
        let Some(image) = self.clip.image(frame, ctx) else { return Svgr::empty() };
        let layer = self.matte.draw(frame, ShaderUniforms::new().image("uClip", &image).float2("uSize", self.size.0, self.size.1));
        fframes::svgr!(<image href={layer.href()} x={x} y={y} width={self.size.0} height="960" />)
    }
}

#[derive(Debug)]
pub struct DemoVideo {
    arrive: Arrive,
    moves: Moves,
    dress: Dress,
    cast: Cast,
}
impl DemoVideo {
    pub fn new() -> Self {
        Self { arrive: Arrive::new(), moves: Moves::new(), dress: Dress::new(), cast: Cast::new() }
    }
}
impl Default for DemoVideo {
    fn default() -> Self {
        Self::new()
    }
}
impl Video for DemoVideo {
    const FPS: usize = 30;
    const WIDTH: usize = WIDTH;
    const HEIGHT: usize = HEIGHT;
    const BACKGROUND_COLOR: Color = Color::WHITE;
    fn duration(&self) -> Duration<'_> {
        Duration::Auto
    }
    fn audio(&self) -> AudioMap<'_> {
        AudioMap::none() // it ends up as a GIF
    }
    fn define_scenes(&self) -> Scenes<'_> {
        Scenes::from(vec![&self.arrive as &dyn Scene, &self.moves, &self.dress, &self.cast])
    }
    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        fframes::svgr!(<svg xmlns="http://www.w3.org/2000/svg" width={WIDTH} height={HEIGHT} viewBox="0 0 1920 1080">
            <rect width="1920" height="1080" fill={MIST} />
            {ctx.render_scenes(&frame)}
        </svg>)
    }
}

/// She uncovers the title by walking past it. Her pace was read off the recorder: x = 395 + 238 px a second, until 1430.
#[derive(Debug)]
struct Arrive {
    film: Film,
    edge: KeyFramesAnimation<f32>,
}
impl Arrive {
    fn new() -> Self {
        Self { film: Film::new("walk.mp4", 0.0..5.8, 1920.0), edge: timeline!(at 0.0 => 4.35, animate 395.0 => 1430.0, Easing::Linear) }
    }
}
impl Scene for Arrive {
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(5.8)
    }
    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        fframes::svgr!(<g font-family={FACE} font-weight="900" font-stretch="condensed">
            <rect y="960" width="1920" height="120" fill="#b3bfc9" />
            <defs><clipPath id="walked"><rect x="0" y="0" width={frame.animate(&self.edge)} height="1080" /></clipPath></defs>
            <g clip-path="url(#walked)" fill={WINE}>
                <text x="130" y="500" font-size="345" letter-spacing="-8">"Desktop"</text>
                <text x="130" y="820" font-size="345" letter-spacing="-8">"Mascot"</text>
            </g>
            {self.film.draw(&frame, ctx, 0.0, 70.0)}
        </g>)
    }
}

/// Four doors, sliding in from above and below in turn.
#[derive(Debug)]
struct Moves {
    films: [Film; 4],
    slides: [KeyFramesAnimation<f32>; 4],
}
impl Moves {
    fn new() -> Self {
        let slide = |at: f32, from: f32| timeline!(at at, animate from => 0.0, Easing::Spring { mass: 1.0, stiffness: 130.0, damping: 20.0 });
        Self {
            films: [("chair.mp4", 0.2), ("dance.mp4", 0.3), ("kneel.mp4", 0.2), ("stretch.mp4", 0.0)].map(|(file, from)| Film::new(file, from..from + 4.2, 560.0)),
            slides: [slide(0.0, 1080.0), slide(0.12, -1080.0), slide(0.24, 1080.0), slide(0.36, -1080.0)],
        }
    }
}
impl Scene for Moves {
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(4.2)
    }
    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let doors: Vec<Svgr> = [("Sits", "#a63446"), ("Dances", "#5b7a94"), ("Kneels", "#e0ad4f"), ("Stretches", "#8fae98")]
            .into_iter()
            .enumerate()
            .map(|(i, (word, colour))| {
                fframes::svgr!(<g transform={Transform::translate(i as f32 * 480.0, frame.animate(&self.slides[i]))}>
                    <rect width="481" height="1080" fill={colour} />
                    <text x="240" y="190" text-anchor="middle" font-size="102" letter-spacing="-2" fill={CREAM}>{word}</text>
                    {self.films[i].draw(&frame, ctx, -40.0, 70.0)}
                </g>)
            })
            .collect();
        fframes::svgr!(<g font-family={FACE} font-weight="900" font-stretch="condensed">{doors}</g>)
    }
}

/// The app's own window beside her while her look changes.
#[derive(Debug)]
struct Dress {
    film: Film,
    window: KeyFramesAnimation<f32>,
}
impl Dress {
    fn new() -> Self {
        Self {
            film: Film::new("dress.mp4", 0.0..6.2, 560.0),
            window: timeline!(at 0.0, animate 900.0 => 0.0, Easing::Spring { mass: 1.0, stiffness: 110.0, damping: 18.0 }),
        }
    }
}
impl Scene for Dress {
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(6.2)
    }
    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let Some(window) = ctx.get_image("window.png") else { return Svgr::empty() };
        fframes::svgr!(<g font-family={FACE} font-weight="900" font-stretch="condensed">
            <rect width="1920" height="1080" fill="#ead3cf" />
            <rect y="960" width="1920" height="120" fill="#d9bcb8" />
            <text x="130" y="300" font-size="212" letter-spacing="-5" fill={WINE}
                transform={frame.animate(timeline!(at 0.1, animate Transform::translate(-1100, 0) => Transform::translate(0, 0), Easing::Spring { mass: 1.0, stiffness: 110.0, damping: 19.0 }))}>"Dress her up"</text>
            <g transform={Transform::translate(0.0, frame.animate(&self.window))}>
                <rect x="126" y="366" width="808" height="720" rx="24" fill={INK} opacity="0.16" />
                <defs><clipPath id="glass"><rect x="130" y="360" width="800" height="800" rx="22" /></clipPath></defs>
                <image href={window.href()} x="130" y="360" width="800" height="800" clip-path="url(#glass)" />
            </g>
            {self.film.draw(&frame, ctx, 1140.0, 70.0)}
        </g>)
    }
}

/// Everyone, in ready-made outfits.
#[derive(Debug)]
struct Cast {
    film: Film,
    rise: KeyFramesAnimation<f32>,
}
impl Cast {
    fn new() -> Self {
        Self {
            film: Film::new("cast.mp4", 0.0..4.4, 1920.0),
            rise: timeline!(at 0.0, animate 330.0 => 0.0, Easing::Spring { mass: 1.0, stiffness: 120.0, damping: 17.0 }),
        }
    }
}
impl Scene for Cast {
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(4.4)
    }
    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        fframes::svgr!(<g font-family={FACE} font-weight="900" font-stretch="condensed" text-anchor="middle">
            <rect width="1920" height="1080" fill={MIST} />
            <rect y="960" width="1920" height="120" fill="#b3bfc9" />
            <text x="960" y="250" font-size="190" letter-spacing="-4" fill={WINE}
                opacity={frame.animate(timeline!(at 0.5 => 0.8, animate 0.0 => 1.0, Easing::EaseOut))}>"All drawn in code"</text>
            <text x="960" y="340" font-size="62" fill={INK}
                opacity={frame.animate(timeline!(at 1.1 => 1.5, animate 0.0 => 1.0, Easing::EaseOut))}>"Swift and SceneKit"</text>
            <g transform={Transform::translate(0.0, frame.animate(&self.rise))}>{self.film.draw(&frame, ctx, 0.0, 70.0)}</g>
        </g>)
    }
}
