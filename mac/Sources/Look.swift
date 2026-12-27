import Foundation

/// The five characters from art/character-sheet.webp, and Pip, who was designed here. They share one skeleton, so every move works for all of them. A `Style` mixes their hair, clothes and nature.
enum Look: String, Choice {
    case original, blazer, buns, bob, ponytail, pip, mira

    var label: String {
        switch self {
        case .original: "Noa"
        case .blazer: "Remy"
        case .buns: "Plum"
        case .bob: "Juno"
        case .ponytail: "Tess"
        case .pip: "Pip"
        case .mira: "Mira"
        }
    }

    /// Her character in a word.
    var temper: String {
        switch self { case .original: "Drowsy"; case .blazer: "Cool"; case .buns: "Cosy"; case .bob: "Lively"; case .ponytail: "Strict"; case .pip: "Cheeky"; case .mira: "Smug" }
    }

    // MARK: Lines

    struct Lines {
        var hello: [String], idle: [String], pat: [String], poke: [String], held: [String], landed: [String], woken: [String], sulk: [String]
        var sit: [String], chair: [String], yawned: [String], danced: [String]
    }
    var lines: Lines {
        switch self {
        case .original: Lines(
            hello: ["...Oh. You're here.", "...Hi."], idle: ["...", "It's quiet. I like it.", "Drink some water. I guess.", "Is it bedtime yet?"],
            pat: ["...That's okay, actually.", "...Don't stop."], poke: ["...What.", "I felt that."], held: ["Ah. Up we go.", "...Put me somewhere nice."],
            landed: ["...Ow.", "Still alive."], woken: ["...Five more minutes.", "I was only blinking."], sulk: ["...I'm not looking at you."],
            sit: ["...My legs are tired.", "I'll just sit here."], chair: ["...A chair. Good.", "...Better than the floor."], yawned: ["...Excuse me.", "I'm awake. Mostly."], danced: ["...Nobody saw that.", "That's all you get."])
        case .blazer: Lines(
            hello: ["Heh. Back already?", "Yo. Slept as badly as me?"], idle: ["Still working? Respect.", "Saved your file yet? Heh.", "I run on two hours and spite.", "Stretch. You're folding in half."],
            pat: ["Heh. Fine, I'll allow it.", "Mind the hood."], poke: ["Hey, the blazer's new.", "Bold move."], held: ["Whoa, free ride!", "Higher. Come on."],
            landed: ["Ten out of ten.", "Meant to do that."], woken: ["Resting my eyes. Obviously.", "Huh? Who? What?"], sulk: ["Nope. Talk to the hood."],
            sit: ["Break time. Doctor's orders.", "Floor's comfy. Try it."], chair: ["Best seat in the house.", "Don't mind me. Heh."], yawned: ["Heh. Contagious, right?", "Coffee. Now."], danced: ["Still got it.", "Tip jar's over there."])
        case .buns: Lines(
            hello: ["Oh, it's you. Good.", "I was here first."], idle: ["This cardigan has seen things.", "We could take a break. A long one.", "Snack time?", "My knee's fine. Thanks for asking."],
            pat: ["Watch the buns!", "...Okay, a little more."], poke: ["Hey!", "I'm soft, not a button."], held: ["Wah! My shoes!", "Where are we going?"],
            landed: ["Oof. Good thing it's a big sweater.", "Bouncy."], woken: ["Mm... is it lunch?", "I wasn't drooling."], sulk: ["Hmph. Admire my buns from behind."],
            sit: ["Break. A long one.", "This spot is mine now."], chair: ["This chair knows me.", "Ahh. Cushion."], yawned: ["Mm... nap o'clock.", "That was a big one."], danced: ["Did the buns stay on?", "Okay, snack time."])
        case .bob: Lines(
            hello: ["Hehe. Found you!", "You should see the other guy."], idle: ["I cut my own hair. Can you tell?", "Hehehe.", "Let's go on an adventure!", "Bandages are basically stickers."],
            pat: ["Hehe! Again!", "Careful, I'm a bit crumpled."], poke: ["Poke war? Poke war!", "Hehe, missed the bruise."], held: ["WHEEE!", "Throw me! Throw me!"],
            landed: ["Again! Again!", "Nothing broken! Probably."], woken: ["I'm up! What'd I miss?", "Dreamt I was winning."], sulk: ["Okay, truce! Truce!"],
            sit: ["Pit stop!", "Sitting is hard. Hehe."], chair: ["Feet off the floor! Hehe.", "Spinny chair next time!"], yawned: ["Not tired! Nope!", "Hehe, I saw your tonsils too."], danced: ["Encore! Encore!", "Did you see the spin?!"])
        case .pip: Lines(
            hello: ["Ta-da! Missed me?", "Aha. Just who I needed."], idle: ["I have a plan. It's mostly snacks.", "Guess what I hid. Go on.", "You look like someone who needs a break.", "I'm not up to anything. Why?"],
            pat: ["Yes, yes. Well earned.", "Mind the clips!"], poke: ["Ooh, brave.", "I'm writing that down."], held: ["My carriage has arrived!", "Onward! To the snacks!"],
            landed: ["And she sticks the landing.", "All part of the plan."], woken: ["I was scheming. Eyes closed.", "Who told you I was asleep?"], sulk: ["Fine. No secret for you."],
            sit: ["Secret meeting. Floor level.", "Come closer. I have an idea."], chair: ["My throne. Obviously.", "The meeting may begin."], yawned: ["Plotting is tiring.", "That was a decoy yawn."], danced: ["Applause goes here.", "Rehearsed it for minutes."])
        case .mira: Lines(
            hello: ["There you are. I was winning without you.", "Good. My audience is here."], idle: ["I'd help, but then you'd learn nothing.", "That's one way to do it.", "I already know how this ends.", "Not bad. I said not bad."],
            pat: ["Acceptable. Continue.", "Mind the hair. It took effort."], poke: ["One point to you. One.", "Bold. Wrong, but bold."], held: ["Careful. Priceless cargo.", "Finally, a proper view."],
            landed: ["Graceful. You may say it.", "The floor lost."], woken: ["I was letting you catch up.", "Hm? Did I win?"], sulk: ["You've lost speaking privileges."],
            sit: ["I'll judge from down here.", "Even I take breaks."], chair: ["The best seat. Naturally.", "This will do."], yawned: ["Winning is exhausting.", "Perfect form, even then."], danced: ["You're welcome.", "Try to keep up next time."])
        case .ponytail: Lines(
            hello: ["You're late.", "Hmph. Finally."], idle: ["Sit up straight.", "Focus. I'm watching.", "That tab isn't work.", "...You're doing fine. Don't make it weird."],
            pat: ["H-hey. My hair.", "...Tch. Fine."], poke: ["Excuse me?", "Do that again. I dare you."], held: ["Put me DOWN.", "This is undignified."],
            landed: ["Unbelievable.", "We're not discussing that."], woken: ["I was thinking. Deeply.", "You saw nothing."], sulk: ["We're done here."],
            sit: ["I'm supervising.", "Good posture. Take notes."], chair: ["Back straight. Like this.", "Finally, a proper chair."], yawned: ["I did not yawn.", "Your work is boring me."], danced: ["Tell no one.", "That was exercise."])
        }
    }
}
