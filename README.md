<img src="art/icon.svg" width="112" alt="The openwaifu icon: Noa peeking over an edge">

# openwaifu

A little 3D anime companion who lives on your Mac desktop. Pick a woman, a man or a mossy bear: they walk along the bottom of the screen, sit down, dance, doze off, and react when you pat them or pick them up.

![openwaifu demo: Noa walks in, you choose Bram the bear from the welcome window, they show their moves and little habits, Noa tries on outfits, then Pip, Mira, the four men and Bram each get a moment before everyone gathers](docs/demo.gif)

[Watch it in full quality](docs/demo.mp4)

## Who can come

The welcome window lets you choose the first time you open the app, and you can switch whenever you like.

![The welcome window three times: the women with Noa waving, the men with Rei waving, and Bram the bear waving](docs/welcome.png)

There are twelve. The women are drowsy **Noa**, cool **Remy**, cosy **Plum**, lively **Juno**, strict **Tess**, cheeky **Pip** and smug **Mira**. The men are quiet **Rei**, unbothered **Sora**, dramatic **Zephyr** and cynical **Kaelen**. The first companion is **Bram**, a gentle bear cub with moss on his head and back. Each has their own lines, way of standing and walk.

## What they can do

This says she, but the men do all of it too, apart from two of the little habits. Bram has a body of his own, so he does things his way: he waddles, sits on a tree stump, hugs, drums on his belly to your music, eats honey during films, waters his moss and has his own dance. You can change his fur, moss, height and scarf. Dances you add yourself are for the women and men.

- **Move around freely.** She floats above your other windows, and only her body catches clicks.
- **React to you.** Stroke her head, poke her, or drag her somewhere else and let go.
- **Keep herself busy.** She waves, stretches, spins, thinks, yawns, kneels, dances, and brings out a chair to sit on. Between those come 21 little habits, like reading a newspaper, twirling her hair, checking her phone, warming her hands on a can, or daydreaming at a desk.
- **Keep time for you.** Set a timer and she holds up a clock and waves when it is done. In focus sessions she studies at her desk for 25 minutes, then calls a 5 minute break. You can change both lengths in Settings.
- **Notice your day.** She says good morning, tells you when it is late, asks for the charger, and welcomes you back. For this she only looks at the time, the battery and how long the Mac has been idle, and nothing is stored or sent. Turn it off in Settings or with Notice My Day in her menu.
- **Join in with what you are doing.** Off until you turn it on in Settings. She puts on headphones when you play music, brings popcorn to a film, studies beside you while you work, and sits quietly in a corner during calls and presentations. She only sees which app is in front, which apps are playing sound, using the microphone or keeping the screen on, and how long the Mac has been idle. For this she cannot see what is in them or which website is open, and nothing is stored or sent.
- **Climb on your windows.** She jumps up, pulls herself onto the top edge, sits there swinging her legs, and rides along when you move the window. Drop her on an edge to seat her yourself. Windows with no room above them get a pull-up instead. She only knows where your windows are, not what is in them, and you can turn it off in Settings.
- **Nudge you off social media.** Off until you turn it on. After 20 minutes of scrolling she turns her back until you stop. macOS asks you once for each browser. She checks the address of the page in front against a short list and forgets it. This works in Safari, Chrome, Brave, Edge, Arc, Vivaldi and Opera, but Firefox and Zen cannot be asked.
- **Change her look.** Mix 22 haircuts, 7 fringe settings and 18 tie settings with 19 tops, patterns, hats, glasses, gloves, scarves, shoes and colours, on a woman or a man.
- **Save your favourites.** There are 21 ready-made looks, or press Surprise Me and save the result as a preset.
- **Suit you.** Settings has her size, speech bubbles, the timer sound, opening when you log in, and the folder with your dances.

## Try it

You need macOS 14 or later and Apple's command line tools (`xcode-select --install`).

```bash
git clone https://github.com/adrianprach/openwaifu.git
cd openwaifu
./mac/build.sh
open "mac/openwaifu.app"
```

The build also runs the checks, so it takes a little while. The welcome window opens the first time. After that, right-click her, or use the menu bar icon, for the menu.

### Update

```bash
./mac/update.sh
```

This gets the latest version, rebuilds the app and opens it again. Your saved looks and settings stay as they are. If you downloaded it before the update script existed, run `git pull` once first.

## How it is made

| Part | Technology |
| --- | --- |
| App and floating window | Swift, AppKit |
| 3D character | SceneKit, with every mesh generated in code instead of loaded from a model file |
| Anime look | Custom shader modifiers for toon shading and glossy hair, plus inverted-hull outlines |
| Movement | A jointed skeleton with skinning, blended poses, and springs for hair, ties and scarves |
| Welcome, settings and customise windows | SwiftUI, with choices and presets kept in the app's settings |
| Checks | A Swift test program that drives the real window, run once per starting character |
| Comparing with reference art | Python and OpenCV |
| First prototype | Clay Engine and TypeScript, with flat drawings |
| Demo video | [fframes](https://github.com/dmtrKovalenko/fframes) (Rust), with footage filmed from the app itself; FFmpeg for the GIF |

### Where things are

- `mac/Sources`: the character. `Body`, `Hair`, `Salon`, `Outfit` and `Wardrobe` build her, `Creature` and `Bram` are the companions, `Mascot` decides what everyone does, `Swing` and `Skin` make her move smoothly.
- `mac/App`: the menu and the welcome, settings and customise windows.
- `mac/Tests`: the checks.
- `demo`: the video above.
- `main.ts` and `src`: the first Clay version.

### Making the demo again

This needs FFmpeg, Rust, and the libraries fframes lists in its own README.

```bash
./demo/record/record.sh
cd demo && cargo run --release -- render -o ../docs/demo.mp4
ffmpeg -y -i ../docs/demo.mp4 -vf "fps=12,scale=800:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=200:stats_mode=diff[p];[b][p]paletteuse=dither=none:diff_mode=rectangle" ../docs/demo.gif
```

## Dances

Her own little dance is built in. She can also play MMD motion files (`.vmd`) that you already have, for the dances listed in `mac/Sources/Motion.swift`. No motion files are included here, because their authors do not allow passing them on. Please follow each author's terms.

## Credits

- Demo lettering: [Noto Sans](https://github.com/notofonts/latin-greek-cyrillic), SIL Open Font License 1.1.
- Built with help from [Claude Code](https://claude.com/claude-code).

## Licence

The code and the character art are under the [MIT License](LICENSE). The font in `demo/media` is not part of that: it stays under the SIL Open Font License 1.1. Dance motion files are not included and keep their authors' own terms.
