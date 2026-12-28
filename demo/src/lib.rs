//! The README demo. She walks across the desktop uncovering the title, you choose who comes, they show what they can do and her little habits,
//! tries on hair and clothes, introduces Pip, Mira, the men and Bram, and brings everyone along. All footage is filmed from the app by `record/record.sh`.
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
    /// Starts it that many seconds into the scene.
    fn at(mut self, seconds: f32) -> Self {
        self.clip = self.clip.at(seconds);
        self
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
    choose: Choose,
    moves: Moves,
    habits: Habits,
    dress: Dress,
    meet: Meet,
    men: Men,
    bear: Bear,
    cast: Cast,
}
impl DemoVideo {
    pub fn new() -> Self {
        Self { arrive: Arrive::new(), choose: Choose::new(), moves: Moves::new(), habits: Habits::new(), dress: Dress::new(), meet: Meet::new(), men: Men::new(), bear: Bear::new(), cast: Cast::new() }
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
        Scenes::from(vec![&self.arrive as &dyn Scene, &self.choose, &self.moves, &self.habits, &self.dress, &self.meet, &self.men, &self.bear, &self.cast])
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
                <text x="130" y="630" font-size="250" letter-spacing="-6">"openwaifu"</text>
            </g>
            {self.film.draw(&frame, ctx, 0.0, 70.0)}
        </g>)
    }
}

/// The app's own welcome window. The pointer tries a few of them, and the wall behind follows whoever is chosen.
#[derive(Debug)]
struct Choose {
    rise: KeyFramesAnimation<f32>,
    across: KeyFramesAnimation<f32>,
    down: KeyFramesAnimation<f32>,
}
/// When each picture takes over, and the wall behind it.
const CHOICES: [(f32, &str, &str); 6] = [
    (0.0, "who-original.png", "#8fa0b1"), (1.3, "who-bob.png", "#7fa3a1"), (2.1, "who-rei.png", "#a88b80"),
    (2.95, "who-zephyr.png", "#8d8794"), (3.85, "who-bram.png", "#94996c"), (4.95, "here.png", "#94996c"),
];
impl Choose {
    fn new() -> Self {
        Self {
            rise: timeline!(at 0.0, animate 1080.0 => 0.0, Easing::Spring { mass: 1.0, stiffness: 110.0, damping: 19.0 }),
            // Juno, Male, Zephyr, Companion, "Bring Him Over".
            across: timeline!(at 0.7 => 1.2, animate 1240.0 => 960.0, Easing::EaseInOut, at 1.6 => 2.0, animate 960.0 => 968.0, Easing::EaseInOut,
                at 2.4 => 2.85, animate 968.0 => 1087.0, Easing::EaseInOut, at 3.3 => 3.75, animate 1087.0 => 1105.0, Easing::EaseInOut, at 4.3 => 4.8, animate 1105.0 => 1455.0, Easing::EaseInOut,
                // Then it strokes his moss.
                at 5.25 => 5.8, animate 1455.0 => 575.0, Easing::EaseInOut, at 5.85 => 6.15, animate 575.0 => 640.0, Easing::EaseInOut, at 6.15 => 6.45, animate 640.0 => 575.0, Easing::EaseInOut, at 6.45 => 6.75, animate 575.0 => 640.0, Easing::EaseInOut),
            down: timeline!(at 0.7 => 1.2, animate 1010.0 => 846.0, Easing::EaseOut, at 1.6 => 2.0, animate 846.0 => 202.0, Easing::EaseInOut,
                at 2.4 => 2.85, animate 202.0 => 846.0, Easing::EaseInOut, at 3.3 => 3.75, animate 846.0 => 202.0, Easing::EaseInOut, at 4.3 => 4.8, animate 202.0 => 958.0, Easing::EaseInOut,
                at 5.25 => 5.8, animate 958.0 => 365.0, Easing::EaseInOut),
        }
    }
}
impl Scene for Choose {
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(7.0)
    }
    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let now = frame.seconds();
        let (_, file, wall) = CHOICES.into_iter().rev().find(|c| now >= c.0).unwrap_or(CHOICES[0]);
        let Some(window) = ctx.get_image(file) else { return Svgr::empty() };
        // The pointer dips a little on each click.
        let press = CHOICES[1..].iter().map(|c| 1.0 - ((now - c.0).abs() / 0.12).min(1.0)).fold(0.0, f32::max);
        fframes::svgr!(<g>
            <rect width="1920" height="1080" fill={wall} />
            <g transform={Transform::translate(0.0, frame.animate(&self.rise))}>
                <rect x="264" y="55" width="1392" height="1000" rx="24" fill={INK} opacity="0.2" />
                <defs><clipPath id="welcome"><rect x="270" y="45" width="1380" height="990" rx="20" /></clipPath></defs>
                <image href={window.href()} x="270" y="45" width="1380" height="990" clip-path="url(#welcome)" />
                <circle cx="299" cy="68" r="9" fill="#ff5f57" />
                <circle cx="329" cy="68" r="9" fill="#febc2e" />
                <circle cx="359" cy="68" r="9" fill="#28c840" />
            </g>
            <g transform={Transform::translate(frame.animate(&self.across), frame.animate(&self.down) + frame.animate(&self.rise) + press * 7.0)}>
                <path d="M0 0 V50 L12 39 L20 58 L29 54 L21 36 H37 Z" fill="#111" stroke="#fff" stroke-width="3.5" stroke-linejoin="round" />
            </g>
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
        Duration::Seconds(3.7)
    }
    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let doors: Vec<Svgr> = [("Sits", "#a63446"), ("Dances", "#5b7a94"), ("Kneels", "#bf7f22"), ("Stretches", "#5d8871")]
            .into_iter()
            .enumerate()
            .map(|(i, (word, colour))| {
                fframes::svgr!(<g transform={Transform::translate(i as f32 * 480.0, frame.animate(&self.slides[i]))}>
                    <rect y="-60" width="481" height="1200" fill={colour} />
                    <text x="240" y="190" text-anchor="middle" font-size="102" letter-spacing="-2" fill={CREAM}>{word}</text>
                    {self.films[i].draw(&frame, ctx, -40.0, 70.0)}
                </g>)
            })
            .collect();
        fframes::svgr!(<g font-family={FACE} font-weight="900" font-stretch="condensed">{doors}</g>)
    }
}

/// One long wall that the camera glides along, past seven of her habits.
#[derive(Debug)]
struct Habits {
    films: [Film; 7],
    glide: KeyFramesAnimation<f32>,
}
const HABITS: [(&str, &str); 7] = [
    ("phone", "Checks her phone"), ("can", "Has a warm drink"), ("pen", "Daydreams"), ("twirl", "Twirls her hair"),
    ("rest", "Slumps on the desk"), ("paper", "Reads the paper"), ("shiver", "Shivers"),
];
const APART: f32 = 560.0;
impl Habits {
    fn new() -> Self {
        Self {
            films: ["phone.mp4", "can.mp4", "pen.mp4", "twirl.mp4", "rest.mp4", "paper.mp4", "shiver.mp4"].map(|file| Film::new(file, 0.0..6.4, 800.0)),
            glide: timeline!(at 0.5 => 5.7, animate 0.0 => -(APART * 7.0 + 190.0 - 1920.0), Easing::EaseInOut),
        }
    }
}
impl Scene for Habits {
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(6.4)
    }
    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let along = frame.animate(&self.glide);
        let spots: Vec<Svgr> = HABITS
            .iter()
            .enumerate()
            .map(|(i, (_, words))| {
                let x = 310.0 + i as f32 * APART;
                if (x + along) < -420.0 || (x + along) > 2340.0 {
                    return Svgr::empty();
                }
                fframes::svgr!(<g transform={Transform::translate(x + along, 0.0)}>
                    <text x="0" y="1046" text-anchor="middle" font-size="60" letter-spacing="-1" fill={CREAM}>{*words}</text>
                    {self.films[i].draw(&frame, ctx, -400.0, 30.0)}
                </g>)
            })
            .collect();
        // The heading drifts more slowly than the wall, so it stays in view for longer.
        fframes::svgr!(<g font-family={FACE} font-weight="900" font-stretch="condensed">
            <rect width="1920" height="1080" fill="#e8c67f" />
            <rect y="920" width="1920" height="160" fill="#5a4a63" />
            <text x="130" y="230" font-size="190" letter-spacing="-5" fill="#5a4a63">"21 little habits"</text>
            {spots}
        </g>)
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

/// Pip fills the screen, then Mira pushes in and takes half of it.
#[derive(Debug)]
struct Meet {
    pip: Film,
    mira: Film,
    push: KeyFramesAnimation<f32>,
}
impl Meet {
    fn new() -> Self {
        Self {
            pip: Film::new("pip.mp4", 0.0..4.4, 800.0),
            mira: Film::new("mira.mp4", 0.0..3.0, 800.0).at(1.4),
            push: timeline!(at 1.4, animate 0.0 => 1.0, Easing::Spring { mass: 1.0, stiffness: 120.0, damping: 20.0 }),
        }
    }
}
impl Scene for Meet {
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(4.4)
    }
    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let push = frame.animate(&self.push);
        fframes::svgr!(<g font-family={FACE} font-weight="900" font-stretch="condensed" text-anchor="middle" font-size="250" letter-spacing="-5" fill={CREAM}>
            <rect width="1920" height="1080" fill="#7fa893" />
            <g transform={Transform::translate(960.0 - 480.0 * push, 0.0)}>
                {self.pip.draw(&frame, ctx, -400.0, 170.0)}
                <text x="0" y="290">"Pip"</text>
            </g>
            <g transform={Transform::translate(1920.0 - 960.0 * push, 0.0)}>
                <rect width="1000" height="1080" fill="#b9778a" />
                {self.mira.draw(&frame, ctx, 80.0, 170.0)}
                <text x="480" y="290">"Mira"</text>
            </g>
        </g>)
    }
}

/// The men, each panel driving in from the right and stopping against the last.
#[derive(Debug)]
struct Men {
    films: [Film; 4],
    drive: [KeyFramesAnimation<f32>; 4],
}
const MEN: [(&str, &str); 4] = [("Rei", "#c08f7a"), ("Sora", "#6f9bb0"), ("Zephyr", "#a9a2b0"), ("Kaelen", "#c49a3f")];
impl Men {
    fn new() -> Self {
        let drive = |at: f32| timeline!(at at, animate 1960.0 => 0.0, Easing::Spring { mass: 1.0, stiffness: 120.0, damping: 21.0 });
        Self {
            films: ["rei.mp4", "sora.mp4", "zephyr.mp4", "kaelen.mp4"].map(|file| Film::new(file, 0.0..3.9, 800.0)),
            drive: [drive(0.0), drive(0.16), drive(0.32), drive(0.48)],
        }
    }
}
impl Scene for Men {
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(3.8)
    }
    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let place = |i: usize| Transform::translate(i as f32 * 480.0 + frame.animate(&self.drive[i]), 0.0);
        let walls: Vec<Svgr> = MEN.iter().enumerate().map(|(i, (name, colour))| {
            fframes::svgr!(<g transform={place(i)}>
                <rect width="1960" height="1080" fill={*colour} />
                <text x="240" y="205" text-anchor="middle" font-size="140" letter-spacing="-3" fill={CREAM}>{*name}</text>
            </g>)
        }).collect();
        // In front of every wall, so Zephyr can reach into the panel beside him.
        let men: Vec<Svgr> = (0..4).map(|i| fframes::svgr!(<g transform={place(i)}>{self.films[i].draw(&frame, ctx, -160.0, 120.0)}</g>)).collect();
        fframes::svgr!(<g font-family={FACE} font-weight="900" font-stretch="condensed">{walls}{men}</g>)
    }
}

/// Bram waddles in while his name grows out of the grass, then he hugs. He arrives 2.6 seconds into the clip.
#[derive(Debug)]
struct Bear {
    film: Film,
    grow: KeyFramesAnimation<f32>,
}
impl Bear {
    fn new() -> Self {
        Self {
            film: Film::new("bram.mp4", 0.0..6.3, 1920.0),
            grow: timeline!(at 0.5, animate 420.0 => 0.0, Easing::Spring { mass: 1.0, stiffness: 60.0, damping: 13.0 }),
        }
    }
}
impl Scene for Bear {
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(6.1)
    }
    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        fframes::svgr!(<g font-family={FACE} font-weight="900" font-stretch="condensed">
            <rect width="1920" height="1080" fill="#d9d3b0" />
            <g transform={Transform::translate(0.0, frame.animate(&self.grow))}>
                <text x="120" y="921" font-size="420" letter-spacing="-10" fill="#4f6b3f">"Bram"</text>
            </g>
            <rect y="920" width="1920" height="160" fill="#4f6b3f" />
            {self.film.draw(&frame, ctx, 0.0, 70.0)}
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
