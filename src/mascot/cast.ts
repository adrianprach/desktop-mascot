import { SRGBColorSpace, Texture } from "three";
import { assets } from "clay";

export type Look = { front: Texture; side: Texture; back: Texture; closed: Texture; happy: Texture };
export type Lines = { hello: string[]; idle: string[]; pat: string[]; poke: string[]; held: string[]; landed: string[]; woken: string[]; sulk: string[] };
export type Character = { id: string; label: string; icon: string; look: Look; lines: Lines };

function look(front: Texture, side: Texture, back: Texture, closed: Texture, happy: Texture): Look {
    for (const texture of [front, side, back, closed, happy]) texture.colorSpace = SRGBColorSpace;
    return { front, side, back, closed, happy };
}

export const CAST: Character[] = [
    {
        id: "original", label: "Original", icon: "assets/mascots/original_icon.png",
        look: look(assets.texture("assets/mascots/original_front.png"), assets.texture("assets/mascots/original_side.png"), assets.texture("assets/mascots/original_back.png"), assets.texture("assets/mascots/original_closed.png"), assets.texture("assets/mascots/original_happy.png")),
        lines: {
            hello: ["...Oh. You're here.", "...Hi."],
            idle: ["...", "It's quiet. I like it.", "Drink some water. I guess.", "Is it bedtime yet?"],
            pat: ["...That's okay, actually.", "...Don't stop."],
            poke: ["...What.", "I felt that."],
            held: ["Ah. Up we go.", "...Put me somewhere nice."],
            landed: ["...Ow.", "Still alive."],
            woken: ["...Five more minutes.", "I was only blinking."],
            sulk: ["...I'm not looking at you."],
        },
    },
    {
        id: "blazer", label: "Blazer", icon: "assets/mascots/blazer_icon.png",
        look: look(assets.texture("assets/mascots/blazer_front.png"), assets.texture("assets/mascots/blazer_side.png"), assets.texture("assets/mascots/blazer_back.png"), assets.texture("assets/mascots/blazer_closed.png"), assets.texture("assets/mascots/blazer_happy.png")),
        lines: {
            hello: ["Heh. Back already?", "Yo. Slept as badly as me?"],
            idle: ["Still working? Respect.", "Saved your file yet? Heh.", "I run on two hours and spite.", "Stretch. You're folding in half."],
            pat: ["Heh. Fine, I'll allow it.", "Mind the hood."],
            poke: ["Hey, the blazer's new.", "Bold move."],
            held: ["Whoa, free ride!", "Higher. Come on."],
            landed: ["Ten out of ten.", "Meant to do that."],
            woken: ["Resting my eyes. Obviously.", "Huh? Who? What?"],
            sulk: ["Nope. Talk to the hood."],
        },
    },
    {
        id: "buns", label: "Space Buns", icon: "assets/mascots/buns_icon.png",
        look: look(assets.texture("assets/mascots/buns_front.png"), assets.texture("assets/mascots/buns_side.png"), assets.texture("assets/mascots/buns_back.png"), assets.texture("assets/mascots/buns_closed.png"), assets.texture("assets/mascots/buns_happy.png")),
        lines: {
            hello: ["Oh, it's you. Good.", "I was here first."],
            idle: ["This cardigan has seen things.", "We could take a break. A long one.", "Snack time?", "My knee's fine. Thanks for asking."],
            pat: ["Watch the buns!", "...Okay, a little more."],
            poke: ["Hey!", "I'm soft, not a button."],
            held: ["Wah! My shoes!", "Where are we going?"],
            landed: ["Oof. Good thing it's a big sweater.", "Bouncy."],
            woken: ["Mm... is it lunch?", "I wasn't drooling."],
            sulk: ["Hmph. Admire my buns from behind."],
        },
    },
    {
        id: "bob", label: "Choppy Bob", icon: "assets/mascots/bob_icon.png",
        look: look(assets.texture("assets/mascots/bob_front.png"), assets.texture("assets/mascots/bob_side.png"), assets.texture("assets/mascots/bob_back.png"), assets.texture("assets/mascots/bob_closed.png"), assets.texture("assets/mascots/bob_happy.png")),
        lines: {
            hello: ["Hehe. Found you!", "You should see the other guy."],
            idle: ["I cut my own hair. Can you tell?", "Hehehe.", "Let's go on an adventure!", "Bandages are basically stickers."],
            pat: ["Hehe! Again!", "Careful, I'm a bit crumpled."],
            poke: ["Poke war? Poke war!", "Hehe, missed the bruise."],
            held: ["WHEEE!", "Throw me! Throw me!"],
            landed: ["Again! Again!", "Nothing broken! Probably."],
            woken: ["I'm up! What'd I miss?", "Dreamt I was winning."],
            sulk: ["Okay, truce! Truce!"],
        },
    },
    {
        id: "ponytail", label: "Side Ponytail", icon: "assets/mascots/ponytail_icon.png",
        look: look(assets.texture("assets/mascots/ponytail_front.png"), assets.texture("assets/mascots/ponytail_side.png"), assets.texture("assets/mascots/ponytail_back.png"), assets.texture("assets/mascots/ponytail_closed.png"), assets.texture("assets/mascots/ponytail_happy.png")),
        lines: {
            hello: ["You're late.", "Hmph. Finally."],
            idle: ["Sit up straight.", "Focus. I'm watching.", "That tab isn't work.", "...You're doing fine. Don't make it weird."],
            pat: ["H-hey. My hair.", "...Tch. Fine."],
            poke: ["Excuse me?", "Do that again. I dare you."],
            held: ["Put me DOWN.", "This is undignified."],
            landed: ["Unbelievable.", "We're not discussing that."],
            woken: ["I was thinking. Deeply.", "You saw nothing."],
            sulk: ["We're done here."],
        },
    },
];
