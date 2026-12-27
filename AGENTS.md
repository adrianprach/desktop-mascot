# Clay project

Read `.clay/AGENTS.md` first. Clay rewrites it to match the installed version, so do not edit it.

- Build models, props and parts with `clay/modeling`, not Three.js geometry, hand-written vertices or Blender. Read `.clay/skills/clay-modeling/SKILL.md` before writing one. Load a model file only when the user provides it.
- Before adding or changing any UI, including a HUD, menu or label, read `.clay/skills/clay-ui/SKILL.md`.

Add notes for this project below.


## This project

`mac/` is the floating desktop version: a Swift app, separate from Clay, with all five characters in jointed 3D (right-click or menu bar > Character). The Clay game still uses the flat drawings.

- `mac/build.sh` tests and builds `mac/Desktop Mascot.app`. `Sources/Look.swift` lists the characters: colours, face, lines. `Body.swift` is the skeleton and body they share plus Original's uniform, `Hair.swift` all the hair, `Outfit.swift` the other four outfits, `Face.swift` the drawn face, `Mascot.swift` the behaviour (she kneels to sit; `seat` folds the legs and the skirt shader's `lap` keeps them covered), `Window.swift` the see-through window.
- `mac/compare.sh` renders her in the pose of `art/original-smooth.webp` and compares the two with OpenCV (in `.venv`), area by area. It prints a table and writes `.agents/compare.png`, plus `.agents/compare-close.png` with her face and hand magnified under a ruler and `.agents/compare-hair.png` with her hair and collar. Look at the picture too: the score misses seams and stray lines.
- `mac/compare_sheet.sh` renders all five from the front, side and back and compares them with `art/character-sheet.webp`: a table, `.agents/sheet-<name>.png` and `.agents/overlap-<name>.png`. All five share Original's build, height and head size from the photo (`Body.slim`, `headSize`, `stretch`), not the sheet's bigger heads, so every sheet score is low on purpose: use it for hair and clothes, not proportions. They have since been slimmed on request (`Body.slim`, `trim`, the narrower jaw in `buildHead`), so Original no longer matches the photo's width and her `compare.sh` score is lower on purpose too. Hair shine and dark roots come from the `glossy` shader; outlines take a deep shade of the part they surround; cloth folds are baked in by `drape`. After changing legs, skirt or `slim`, look at the kneeling pose from every side for knees or shoes showing through.
- Proportions follow the Miku PMX the user likes, on request: heads are about 17% of the height, chin to crown (hers is 15.5%; the bottom of her face mesh is neck, so measure from the chin). The jaw follows her outline: full cheeks to just under the eyes, then a quick curve to a small chin (`rows` in `buildHead`). `headSize` sets the head and `Body.grown` scales the whole figure; change them together, and `Body.brow` (the head's height for clicks and gaze) with them. The user found a 16% head on a slimmer, taller body too long and skinny. Nothing of that model is used, because its readme forbids it.
- `Swing.swift` holds the springs: eight groups of locks and one for the tie, ribbon or scarf. Hair stores its group number in texture coordinate y (`Hair.group`), and ties store how freely each point hangs (`Body.loose`).
- `Motion.swift` plays MMD dances (.vmd) on our skeleton, letting normal leaning through and easing only deep bends (`upright`, `soft`); limiting from zero made her stiff. Blinks and lip movements in the file drive her face. Files are read from the user's Tsukisoi folder (`Dance.folder`) and must never be copied into this project or shared: their authors forbid passing them on. `Dance.known` lists only dances that were watched on these characters and whose terms allow it. Pocky Dance: motion tktk, choreography てちてち (みっちゃら & えてろ), non-commercial only. UNDEAD: song YOASOBI, dances traced from 吉田佳音 and 三桜じゅり, motion Taro²; Robot: Otokamu. Whole songs by tktk, personal non-commercial use with credit: Ready Steady (song Giga, choreography Agustin Kim), Moonwalker (yama, ツキ; the version that travels less), Dance Deggee (前線, Agustin Kim), Underdog (アンダードッグ, 傘村トータ; choreography tktk). `long` keeps them out of what she starts by herself; `face` names the author's separate expression file in the community downloads. Left out after watching: Otokamu grooves (nearly still), Alice in N.Y. (low wide lunges), Ogyogi Yoku Ne (wanders), and WAVE and Kamippoi-na (MMD tools only).
- After `compare_sheet.sh`, `.venv/bin/python -W ignore tools/side_heads.py .agents head` (or `body`) puts the side views next to the sheet with a ruler, as `.agents/side-head-1/2.png` and `side-body-1/2.png`; `tools/sheet_pairs.py .agents` does the same for all three views.
- `mac/Tests/main.swift` drives the real window off screen. `build.sh` runs it once per character, side by side, and writes `.build/moves-<name>.png` with every movement.

### Clay game

A desktop mascot with five switchable characters taken from `art/character-sheet.webp`. Keep them innocent, platonic companions.

- `python3 tools/cut_sheet.py` cuts the views out of the sheet; `python3 tools/make_faces.py` then makes the closed and happy eyes and the picker portraits.
- `src/mascot/cast.ts` lists the characters and their lines. `figure.ts` draws and bends a drawing. `behavior.ts` holds the moods and reactions.
- `clay test .agents/touch.ts --size 900x640` covers switching, patting, poking and dragging; `clay test .agents/moods.ts --size 900x640 --timeout 300` covers walking, sulking and sleeping. They are independent, so run them side by side, each with `CLAY_DATA_DIR` set to its own temporary folder to keep the real save untouched.

Clothes: `fitted` in Body.swift shortens long tops to the hip (`hem`) and takes them in; `trim` sets the waist and hem width of everything. The user found the sheet's long, straight cut baggy. Skirt length is unchanged on purpose: it must cover her when she dances and kneels.
Hands: `Body.grasp` bends the fingers in the vertex shader, one drawing per hand, driven by `Stance.fingers` from the dance files. `Stance.open` is the modelled relaxed hand, used for everything but dances.

Posture: standing, she rests on one leg and then the other (`Pose.tilt`, soft knee on the other side), arms close and slightly bent, fingers curled (`Stance.easy`). The user found the straight, even stance awkward next to Miku. Short tops end at a high waist with a waistband; the skirt above her hips is a second piece on her chest so it bends with her.

Skirt cover: `Body.skirtCover` pushes the cloth outside both thighs (`legA`/`legB` are the thigh directions, set each frame), so a leg never shows through while dancing. If leg spacing or thickness changes, change the hip points and radius there and `leg`/`ankle` in `Motion.swift` too.

Head and waist: the user found the head too big, the neck hidden and the waist too thin next to Miku, so `headSize` is .642/.625 and the head sits 0.013 higher for a short visible neck (0.026 looked like a giraffe). The waist is taken in less in `trim` and `fitted`. Do not slim it again.

Smooth joints (`Skin.swift`), Original only so far: `Look.supple` turns on a second spine joint (`waist`, `chest`), a separate `neck`, shoulders (`collar`), toes, and helper joints that share out twists and deep bends. Her body, clothes and ribbon become one surface bound in the assembled pose, so standing looks as modelled. Skirt, hands, head and hair are still their own drawings. The other four get the same `Stance` with those turns folded into the joints they have (`Body.hold`). To switch another on, add it to `supple`; long tops (`topMaterial`, `topSway`) need work first, because their shader measures from the chest and a bound surface is drawn from the root. Arm twist is an angle (`twist`, and `wound` for the middle of the sleeve, which unwinds over half a second): as a rotation it flipped over at half a turn, and left alone it wound up for several turns in Underdog. Always set poses through `Body.hold`, not on the joints directly.

Chair and poses: `Chair.swift` is a little school chair in the scene, shown only while needed. Sitting on it has its own cloth shape (`Body.lapShape`, driven by the `chair` uniform; kneeling uses `lap`) and puts her thighs level on the cushion; `perch` is 1 for the chair and 0 for the floor and only changes while she stands. Left alone she takes the chair before nodding off. `bow`, `think`, `hips` and `behind` are standing poses; their arm angles were solved for a wrist position, so solve again instead of guessing if arm lengths change. `Pose.wrist` and `Pose.curl` turn and close the hands.

Screen edges: the window must never straddle two screens, or macOS passes it back and forth and she flickers. `Floater.tick` keeps the panel inside one screen and slides `view` and `overlay` within it. `Body.hipLine` is the slight curve at her hips.
