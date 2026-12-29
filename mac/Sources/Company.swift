import Foundation

/// Time she keeps for you: a plain timer, or focus sessions with breaks between them.
struct Countdown: Equatable {
    enum Kind { case timer, focus, rest }
    var kind: Kind, length: TimeInterval, ends: Date
    static let focus: TimeInterval = 25 * 60, rest: TimeInterval = 5 * 60
    init(_ kind: Kind, _ length: TimeInterval, from now: Date) { self.kind = kind; self.length = length; ends = now.addingTimeInterval(length) }
    /// Counted from the clock on the wall, so it stays right when the Mac has been asleep.
    func left(_ now: Date) -> TimeInterval { max(0, ends.timeIntervalSince(now)) }

    static func words(_ seconds: TimeInterval) -> String {
        let s = Int(seconds.rounded(.up)), m = s / 60 % 60
        return s >= 3600 ? String(format: "%d:%02d:%02d", s / 3600, m, s % 60) : String(format: "%d:%02d", m, s % 60)
    }
    /// "10" is ten minutes and "1:30" a minute and a half. Nothing over ten hours.
    static func read(_ text: String) -> TimeInterval? {
        let parts = text.trimmingCharacters(in: .whitespaces).split(separator: ":", omittingEmptySubsequences: false).map(String.init)
        guard parts.count < 3, parts.allSatisfy({ !$0.isEmpty && $0.count < 5 && $0.allSatisfy { ("0"..."9").contains($0) } }) else { return nil }
        let n = parts.map { Double($0)! }
        guard n.count == 1 || n[1] < 60 else { return nil }
        let s = n[0] * 60 + (n.count == 2 ? n[1] : 0)
        return s > 0 && s <= 36000 ? s : nil
    }
}

/// What she can tell about your day. No keys, windows or files: only the time, the battery and how long the Mac has been left alone.
struct Senses {
    var now: Date, away: TimeInterval, battery: Int?, plugged: Bool
    var calendar = Calendar.current
    var hour: Int { calendar.component(.hour, from: now) }
    var day: Date { calendar.startOfDay(for: now) }
    /// One night runs past midnight.
    var night: Date { calendar.startOfDay(for: now.addingTimeInterval(-5 * 3600)) }
    var late: Bool { hour >= 23 || hour < 5 }
}
/// What she has already remarked on, so she says each thing once.
struct Memory { var last: Date?, gone = false, morning: Date?, night: Date?, hungry = false }

extension Mascot {
    var focusing: Bool { countdown?.kind == .focus }
    private var free: Bool { mode != .held && mode != .fall && !posing }
    private var notes: Look.Notes { stage.style.nature.notes }

    func count(_ seconds: TimeInterval) {
        countdown = Countdown(.timer, seconds, from: now()); shown = false
        say(notes.timer, always: true); ask(Habit.clock)
    }
    func focus() {
        countdown = Countdown(.focus, focusLength, from: now())
        say(notes.focus, always: true); ask(Habit.study)
    }
    func stopCounting() {
        let worked = focusing; countdown = nil
        if worked && free && seated { perform(.idle) }
    }
    /// The last few seconds of a timer, which she counts down holding the clock.
    var lastMoments: Bool { countdown.map { $0.kind == .timer && $0.left(now()) <= 10 } ?? false }

    func watch() {
        guard let c = countdown else { return }
        if c.left(now()) > 0 {
            if lastMoments && !shown && free && c.length >= 20 { shown = true; perform(Habit.clock) }
            return
        }
        switch c.kind {
        case .timer: countdown = nil; say(notes.ring, always: true); if free { perform(.wave) }
        case .focus: countdown = Countdown(.rest, restLength, from: now()); say(notes.rest, always: true); if free { perform(.stretch) }
        case .rest: countdown = Countdown(.focus, focusLength, from: now()); say(notes.again, always: true); if free { perform(Habit.study) }
        }
        onRing()
    }
    /// What she does at the desk while you work: mostly writing.
    var studying: Habit { stage.companion != nil ? .study : [.study, .study, .pen, .prop, .trace].randomElement()! }

    /// Remark on one thing at a time, and only while somebody is there.
    func notice(_ s: Senses) {
        if s.away > 600 || memory.last.map({ s.now.timeIntervalSince($0) > 600 }) ?? false { memory.gone = true }
        memory.last = s.now; late = s.late
        guard s.away < 30, free, !hushed else { return }
        if let b = s.battery {
            if s.plugged && memory.hungry { memory.hungry = false; if !focusing { say(notes.charged); return } }
            if !s.plugged && b <= 20 && !memory.hungry { memory.hungry = true; say(notes.battery); return }
        }
        guard !focusing, doing != .watching else { memory.gone = false; return }
        let standing = [.idle, .walk, .sit, .chair, .sleep, .habit].contains(mode)
        if (5..<11).contains(s.hour) && memory.morning != s.day { memory.morning = s.day; memory.gone = false; say(notes.morning); if standing { perform(.wave) }; return }
        if memory.gone { memory.gone = false; say(notes.back); if standing { perform(.wave) }; return }
        if s.late && memory.night != s.night { memory.night = s.night; say(notes.night); if standing { perform(.yawn) } }
    }
}

extension Look {
    /// What each of them says about time and your day.
    struct Notes { var timer: [String], ring: [String], focus: [String], rest: [String], again: [String], morning: [String], night: [String], back: [String], battery: [String], charged: [String] }
    var notes: Notes {
        switch self {
        case .original: Notes(timer: ["...I'll watch the clock."], ring: ["...Time's up.", "It's done. ...Hey."], focus: ["...Let's be quiet together."], rest: ["...Break. Stand up a bit."], again: ["...Okay. Back to it."],
            morning: ["...Morning. Already?"], night: ["...It's late. We should sleep."], back: ["...Oh. You came back."], battery: ["...The battery's low. Like me."], charged: ["...Mm. Better."])
        case .blazer: Notes(timer: ["Clock's running. No pressure."], ring: ["Ding. Time's up.", "And that's time. Heh."], focus: ["Heads down. I'll cover for you."], rest: ["Break. Coffee's calling."], again: ["Round two. Let's go."],
            morning: ["Morning. You look how I feel."], night: ["Still up? Same. Bad idea, though."], back: ["Heh. Knew you'd be back."], battery: ["Battery's running on spite. Plug it in."], charged: ["Ahh. Power."])
        case .buns: Notes(timer: ["I'll hold the clock. You do the thing."], ring: ["It's done! Is it food?", "Time's up."], focus: ["Fine, we study. Then snacks."], rest: ["Snack break. Finally."], again: ["Aw. Back to the desk."],
            morning: ["Morning. Breakfast first."], night: ["It's blanket time, you know."], back: ["There you are. Bring snacks?"], battery: ["The computer's hungry too. Charger?"], charged: ["Yum. Electricity."])
        case .bob: Notes(timer: ["Go go go! It's ticking!"], ring: ["TIME! Did we win?", "Ding ding ding!"], focus: ["Study mode! I can sit still! Watch!"], rest: ["Recess! Up, up, up!"], again: ["Back to it! Race you!"],
            morning: ["Good morning! What are we doing?!"], night: ["It's so late! Hehe. Bed, though."], back: ["You're back! You're back!"], battery: ["Uh-oh, low battery! Find the charger!"], charged: ["Full speed! Hehe!"])
        case .ponytail: Notes(timer: ["I'm timing you. Precisely."], ring: ["Time. Pencils down.", "That's time."], focus: ["Sit straight. We begin now."], rest: ["You earned a break. Take it."], again: ["Break's over. Focus."],
            morning: ["Good morning. You're on time. Good."], night: ["Go to bed. That's an order."], back: ["You took your time."], battery: ["Your battery is low. Plan ahead."], charged: ["Good. Was that so hard?"])
        case .pip: Notes(timer: ["The countdown to my plan begins."], ring: ["Time's up! All part of the plan.", "Aha! Time."], focus: ["Secret project time. Shh."], rest: ["Break! Snacks, phase one."], again: ["Phase two. To the desk!"],
            morning: ["Morning! I've been plotting for hours."], night: ["Even masterminds sleep, you know."], back: ["You're back! I touched nothing. Why?"], battery: ["Low battery. I suspect sabotage."], charged: ["Power! More power!"])
        case .mira: Notes(timer: ["I'll time you. Impress me."], ring: ["Time. Did you win?", "Time's up. I was counting."], focus: ["We focus now. First to fidget loses."], rest: ["Break. You kept up. Mostly."], again: ["Rematch. To the desk."],
            morning: ["Good morning. I was up first."], night: ["Sleep. You can try to beat me tomorrow."], back: ["You're back. I kept your place."], battery: ["Low battery. Even you can fix that."], charged: ["See? You can be taught."])
        case .rei: Notes(timer: ["I'll count. I count anyway."], ring: ["Time. To the second.", "That's it. Done."], focus: ["Focus. My favourite part."], rest: ["Break. Look out of a window."], again: ["Again. You know how."],
            morning: ["Morning. I never went to bed."], night: ["It's late. Take it from me."], back: ["You were gone a while. I noticed."], battery: ["Battery's low. I did the maths."], charged: ["Good. More hours."])
        case .sora: Notes(timer: ["I'll keep time. You needn't look."], ring: ["Your time, as requested.", "That would be all."], focus: ["Let us begin. Calmly."], rest: ["A pause. You've earned it."], again: ["Shall we continue?"],
            morning: ["Good morning. You look well."], night: ["It is rather late. Do rest."], back: ["Welcome back."], battery: ["The battery is low. When convenient."], charged: ["Splendid. All is in order."])
        case .zephyr: Notes(timer: ["The hourglass turns!"], ring: ["The hour has come!", "Time falls. Rise!"], focus: ["Into the shadows. We focus."], rest: ["Retreat! Seek snacks."], again: ["Once more, into the dark!"],
            morning: ["The sun. We meet again."], night: ["My hour. Not yours. Sleep."], back: ["The chosen one returns!"], battery: ["Its power fades. The charger!"], charged: ["Unlimited... well. Some power."])
        case .kaelen: Notes(timer: ["Clock's ticking. Always is."], ring: ["Time's up, kid.", "That's the bell."], focus: ["Eyes down. I'll watch the door."], rest: ["Take five. Stretch those knees."], again: ["Back on the case."],
            morning: ["Morning. Allegedly."], night: ["Nothing good happens this late. Bed."], back: ["Knew you'd show."], battery: ["Running on fumes. Like me."], charged: ["Good as new. Lucky machine."])
        case .damian: Notes(timer: ["Noted. You have my full attention."], ring: ["Time. Next item.", "That's time. Good."], focus: ["Phones away. We begin."], rest: ["Break. A real one. Stand up."], again: ["Back to the table."],
            morning: ["Good morning. Have you eaten?"], night: ["It's late. The work will keep. Go."], back: ["You're back. We held your seat."], battery: ["Your battery is low. Handle it."], charged: ["Good. Handled."])
        case .bram: Notes(timer: ["I'll hold the clock. Big paws."], ring: ["It's time! I think.", "The clock did its thing."], focus: ["You do yours. I have a book."], rest: ["Stretch like a bear. Like this."], again: ["Back to our page."],
            morning: ["Morning. The dew was good today."], night: ["Even the owls say it's late."], back: ["You're back! The moss missed you."], battery: ["Your machine wants its honey."], charged: ["Mm. Full belly."])
        }
    }
}
