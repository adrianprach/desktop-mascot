import Foundation

/// The five characters from art/character-sheet.webp, Pip, who was designed here, and five men after sheets of the user's own. They share one skeleton, so every move works for all of them. Bram, the last, is a companion: a creature with joints of his own. A `Style` mixes their hair, clothes and nature.
enum Look: String, Choice {
    case original, blazer, buns, bob, ponytail, pip, mira
    case rei, sora, zephyr, kaelen, damian
    case bram

    var label: String {
        switch self {
        case .original: "Noa"
        case .blazer: "Remy"
        case .buns: "Plum"
        case .bob: "Juno"
        case .ponytail: "Tess"
        case .pip: "Pip"
        case .mira: "Mira"
        case .rei: "Rei"
        case .sora: "Sora"
        case .zephyr: "Zephyr"
        case .kaelen: "Kaelen"
        case .damian: "Damian"
        case .bram: "Bram"
        }
    }
    var gender: Gender { self == .bram ? .companion : [.rei, .sora, .zephyr, .kaelen, .damian].contains(self) ? .male : .female }
    /// Everyone on the human skeleton.
    static let people = allCases.filter { $0.gender != .companion }

    /// Her character in a word.
    var temper: String {
        switch self { case .original: "Drowsy"; case .blazer: "Cool"; case .buns: "Cosy"; case .bob: "Lively"; case .ponytail: "Strict"; case .pip: "Cheeky"; case .mira: "Smug"
        case .rei: "Quiet"; case .sora: "Unbothered"; case .zephyr: "Dramatic"; case .kaelen: "Cynical"; case .damian: "Stern"; case .bram: "Gentle" }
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
            landed: ["A perfect landing. Naturally.", "All part of the plan."], woken: ["I was scheming. Eyes closed.", "Who told you I was asleep?"], sulk: ["Fine. No secret for you."],
            sit: ["Secret meeting. Floor level.", "Come closer. I have an idea."], chair: ["My throne. Obviously.", "The meeting may begin."], yawned: ["Plotting is tiring.", "That was a decoy yawn."], danced: ["Applause goes here.", "Rehearsed it for minutes."])
        case .mira: Lines(
            hello: ["There you are. I was winning without you.", "Good. My audience is here."], idle: ["I'd help, but then you'd learn nothing.", "That's one way to do it.", "I already know how this ends.", "Not bad. I said not bad."],
            pat: ["Acceptable. Continue.", "Mind the hair. It took effort."], poke: ["One point to you. One.", "Bold. Wrong, but bold."], held: ["Careful. Priceless cargo.", "Finally, a proper view."],
            landed: ["Graceful. You may say it.", "The floor lost."], woken: ["I was letting you catch up.", "Hm? Did I win?"], sulk: ["You've lost speaking privileges."],
            sit: ["I'll judge from down here.", "Even I take breaks."], chair: ["The best seat. Naturally.", "This will do."], yawned: ["Winning is exhausting.", "Perfect form, even then."], danced: ["You're welcome.", "Try to keep up next time."])
        case .rei: Lines(
            hello: ["Oh. Hey.", "You're here. Okay."], idle: ["I finished that in my head already.", "Mm. Don't mind me.", "You missed a comma. Somewhere.", "The coat's fine. It lives like this."],
            pat: ["...You're messing up the mess.", "Mm. Okay."], poke: ["I'm awake. Technically.", "Yes?"], held: ["This is new.", "I weigh less than I look."],
            landed: ["Calculated.", "The coat broke my fall."], woken: ["I was solving something.", "Did I miss anything? No?"], sulk: ["I'll be over here. Thinking."],
            sit: ["Floor's good for thinking.", "Five minutes. Maybe ten."], chair: ["A chair. Efficient.", "Good. Now I can think."], yawned: ["Late night. Good book.", "Sleep is a rumour."], danced: ["That was statistics.", "Please forget that."])
        case .sora: Lines(
            hello: ["Ah. Right on time.", "Good to see you. Shall we?"], idle: ["No rush. It will get done.", "Tea would be nice about now.", "Everything's in order.", "You worry more than the work does."],
            pat: ["How kind. Mind the ribbon.", "You may."], poke: ["Did you need something?", "Precise. Well aimed."], held: ["Lovely view, thank you.", "Do take your time."],
            landed: ["Not a button out of place.", "Quite all right."], woken: ["Good morning. Or evening.", "I was resting my glasses."], sulk: ["I'll wait until you're finished."],
            sit: ["The floor has its charms.", "Join me, if you like."], chair: ["Much obliged.", "Now this is civilised."], yawned: ["Pardon me.", "How unlike me."], danced: ["One keeps in practice.", "Thank you, thank you."])
        case .zephyr: Lines(
            hello: ["At last. The shadows whispered of you.", "You summoned me. Wisely."], idle: ["The cape stays on.", "Darkness gathers. Or it's lunchtime.", "I sense a great task. Yours.", "Even the night saves its files."],
            pat: ["You dare... continue.", "None may touch the hair. Except you."], poke: ["Who strikes at me?!", "A worthy attack."], held: ["I ascend!", "Behold! Flight!"],
            landed: ["The ground trembles.", "I meant to descend."], woken: ["I dreamt of thrones.", "Who disturbs the darkness?"], sulk: ["I turn my cape on you."],
            sit: ["I rest. The realm may wait.", "A humble throne. It will do."], chair: ["At last, my throne.", "Kneel. Or don't. It's fine."], yawned: ["Even shadows tire.", "A yawn from the abyss."], danced: ["The prophecy is complete.", "Tell the bards."])
        case .kaelen: Lines(
            hello: ["Back again. Figures.", "You. Good. I guess."], idle: ["Deadlines. They always find you.", "I've seen worse code. Not often.", "Coffee's cold. So's the world.", "Trust no one. Back up your files."],
            pat: ["...Tell anyone and I deny it.", "Watch the shades."], poke: ["Careful, kid.", "I've been poked by worse."], held: ["I'm too old for this.", "Easy. The coat's vintage."],
            landed: ["Had worse landings.", "My knees heard that."], woken: ["I was watching. Eyes closed.", "One eye was open. Probably."], sulk: ["Not my case."],
            sit: ["My knees thank you.", "Long day. They all are."], chair: ["About time.", "Best thing that's happened all day."], yawned: ["Been up since Tuesday.", "Coffee stopped working."], danced: ["That never happened.", "Cost me my good knee."])
        case .damian: Lines(
            hello: ["You're here. Good. Sit.", "Right on time. I noticed."], idle: ["One thing at a time. Properly.", "Eat something. That isn't a suggestion.", "Good work doesn't need an audience.", "I've cleared my afternoon. For this."],
            pat: ["...The hair, too? Fine.", "This stays between us."], poke: ["You have my attention.", "State your business."], held: ["Mind the suit.", "I have a meeting. Down there."],
            landed: ["On my feet. As usual.", "Not a crease."], woken: ["I was reviewing. Internally.", "What did I miss? Be brief."], sulk: ["This meeting is over."],
            sit: ["The floor. In this suit.", "Two minutes. I'm counting."], chair: ["Good. Let's begin.", "Now we can talk."], yawned: ["That was not a yawn.", "Long week. It's Monday."], danced: ["Strike that from the record.", "Nobody saw. Correct?"])
        case .bram: Lines(
            hello: ["Oh! Hello. You smell like tea.", "There you are. I kept your spot warm."], idle: ["A leaf fell. I saw it.", "My mushrooms say hi.", "No hurry. Moss takes years.", "Is that rain? No? All right."],
            pat: ["Mmm. Right on the moss.", "That's the spot."], poke: ["Oof. Squishy, isn't it?", "Boop yourself."], held: ["Oh! I'm a bird.", "Mind the mushrooms!"],
            landed: ["Soft landing. I brought my own.", "Thump. That was me."], woken: ["Is it spring?", "Mm. I dreamt of honey."], sulk: ["I'm a rock now. A mossy one."],
            sit: ["Down we go. Oof.", "The ground is nice here."], chair: ["This stump is older than us.", "Stump! My favourite."], yawned: ["That was a winter yawn.", "Hibernation called."], danced: ["Did the forest see?", "My leaves are dizzy."])
        case .ponytail: Lines(
            hello: ["You're late.", "Hmph. Finally."], idle: ["Sit up straight.", "Focus. I'm watching.", "That tab isn't work.", "...You're doing fine. Don't make it weird."],
            pat: ["H-hey. My hair.", "...Tch. Fine."], poke: ["Excuse me?", "Do that again. I dare you."], held: ["Put me DOWN.", "This is undignified."],
            landed: ["Unbelievable.", "We're not discussing that."], woken: ["I was thinking. Deeply.", "You saw nothing."], sulk: ["We're done here."],
            sit: ["I'm supervising.", "Good posture. Take notes."], chair: ["Back straight. Like this.", "Finally, a proper chair."], yawned: ["I did not yawn.", "Your work is boring me."], danced: ["Tell no one.", "That was exercise."])
        }
    }
}
