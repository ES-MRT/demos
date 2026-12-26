//! The people, what they said and what they will answer. Everything happens in memory: nothing is sent or kept.

use std::time::Duration;

use bk::platform::Timers;
use bk::prelude::*;

use super::motion;

/// How a message arrives. Bubble effects move the bubble, text effects its letters and screen effects fill the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageEffect {
    Slam,
    Loud,
    Gentle,
    InvisibleInk,
    Ripple,
    Shake,
    Jitter,
    Balloons,
    Confetti,
    Fireworks,
}

impl MessageEffect {
    pub const BUBBLE: [Self; 4] = [Self::Slam, Self::Loud, Self::Gentle, Self::InvisibleInk];
    pub const TEXT: [Self; 3] = [Self::Ripple, Self::Shake, Self::Jitter];
    pub const SCREEN: [Self; 3] = [Self::Balloons, Self::Confetti, Self::Fireworks];

    pub fn all() -> impl Iterator<Item = Self> {
        (Self::BUBBLE.into_iter())
            .chain(Self::TEXT)
            .chain(Self::SCREEN)
    }

    /// The name of its launch argument, its title and what is sent when the field is empty.
    const fn texts(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Slam => ("slam", "Slam", "Nailed it!"),
            Self::Loud => ("loud", "Loud", "WE ARE GOING!"),
            Self::Gentle => ("gentle", "Gentle", "Sleep well."),
            Self::InvisibleInk => (
                "invisibleInk",
                "Invisible Ink",
                "The key is under the blue pot.",
            ),
            Self::Ripple => ("ripple", "Ripple", "The lake was so calm today."),
            Self::Shake => ("shake", "Shake", "It is minus nine degrees here."),
            Self::Jitter => ("jitter", "Jitter", "Four coffees and counting."),
            Self::Balloons => ("balloons", "Balloons", "Happy birthday, Mara!"),
            Self::Confetti => ("confetti", "Confetti", "Congratulations on the new boat!"),
            Self::Fireworks => ("fireworks", "Fireworks", "Happy new year!"),
        }
    }

    pub const fn name(self) -> &'static str {
        self.texts().0
    }

    pub const fn title(self) -> &'static str {
        self.texts().1
    }

    pub const fn sample(self) -> &'static str {
        self.texts().2
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::all().find(|effect| effect.name() == name)
    }

    /// Some words bring their own effect.
    pub fn automatic(text: &str) -> Option<Self> {
        let text = text.to_lowercase();
        [
            ("happy birthday", Self::Balloons),
            ("congratulations", Self::Confetti),
            ("happy new year", Self::Fireworks),
        ]
        .into_iter()
        .find_map(|(words, effect)| text.contains(words).then_some(effect))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reaction {
    Heart,
    Like,
    Dislike,
    Laugh,
    Stress,
    Question,
}

impl Reaction {
    pub const ALL: [Self; 6] = [
        Self::Heart,
        Self::Like,
        Self::Dislike,
        Self::Laugh,
        Self::Stress,
        Self::Question,
    ];

    pub const fn title(self) -> &'static str {
        match self {
            Self::Heart => "Heart",
            Self::Like => "Like",
            Self::Dislike => "Dislike",
            Self::Laugh => "Laugh",
            Self::Stress => "Emphasis",
            Self::Question => "Question",
        }
    }

    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Heart => "heart.fill",
            Self::Like => "hand.thumbsup.fill",
            Self::Dislike => "hand.thumbsdown.fill",
            Self::Laugh => "face.smiling.inverse",
            Self::Stress => "exclamationmark.2",
            Self::Question => "questionmark",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Content {
    /// The other person is typing. The same bubble then takes the text.
    Typing,
    Text(String),
    /// A landscape drawn from this number.
    Picture(u64),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Message {
    pub id: u64,
    pub content: Content,
    pub is_mine: bool,
    pub effect: Option<MessageEffect>,
    pub reaction: Option<Reaction>,
    /// Grows each time the effect plays.
    pub plays: usize,
}

impl Message {
    pub fn is_typing(&self) -> bool {
        self.content == Content::Typing
    }

    pub fn summary(&self) -> &str {
        match &self.content {
            Content::Typing => "…",
            Content::Text(text) => text,
            Content::Picture(_) => "Picture",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Receipt {
    Delivered,
    Read,
}

impl Receipt {
    pub const fn title(self) -> &'static str {
        match self {
            Self::Delivered => "Delivered",
            Self::Read => "Read",
        }
    }
}

/// What the other person does after a message of yours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reply {
    text: &'static str,
    reaction: Option<Reaction>,
    effect: Option<MessageEffect>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Conversation {
    pub name: &'static str,
    pub time: &'static str,
    pub messages: Vec<Message>,
    replies: Vec<Reply>,
    pub unread: usize,
    /// Shown under the last message, if it is yours.
    pub receipt: Option<Receipt>,
}

impl Conversation {
    pub fn is_typing(&self) -> bool {
        self.messages.last().is_some_and(Message::is_typing)
    }

    /// The last message that is written.
    pub fn last(&self) -> Option<&Message> {
        self.messages
            .iter()
            .rev()
            .find(|message| !message.is_typing())
    }

    pub fn summary(&self) -> &str {
        self.last().map_or("", Message::summary)
    }
}

/// What happens after something else. Each step says which one follows and when.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// A message of yours starts its effect: the bubble has to be there before it can.
    Play(&'static str, u64),
    Deliver(&'static str),
    Read(&'static str),
    React(&'static str, Reply),
    /// The other person starts typing.
    Receive(&'static str, Reply),
    /// The three dots become the text.
    Write(&'static str, u64, Reply),
}

impl Step {
    fn animation(self) -> Option<Animation> {
        match self {
            Self::Play(..) => None,
            Self::Deliver(_) | Self::Read(_) => Some(motion::SETTLE),
            Self::React(..) => Some(motion::POP),
            Self::Receive(..) => Some(motion::ARRIVE),
            Self::Write(..) => Some(motion::MORPH),
        }
    }
}

/// A step and the seconds until it.
pub type Next = Option<(f64, Step)>;

/// Someone else writes while you look at a conversation.
pub const INTERRUPTION: Step = Step::Receive(
    "Jonas Berg",
    Reply {
        text: "The ferry is back in service!",
        reaction: None,
        effect: None,
    },
);

#[derive(Clone, PartialEq)]
pub struct Store {
    pub conversations: Vec<Conversation>,
    pub selection: &'static str,
    /// The message whose reactions are open.
    pub reacting: Option<u64>,
    /// The picture that fills the window.
    pub zoomed: Option<u64>,
    /// The screen effect that plays, with a number that changes each time.
    pub screen_effect: Option<(MessageEffect, usize)>,
    /// The last bubble that slammed down, which pushes the others away, and how many did.
    pub slam: (u64, usize),
    last_id: u64,
}

impl Store {
    pub fn new() -> Self {
        Self {
            conversations: samples(),
            selection: "Mara Okafor",
            reacting: None,
            zoomed: None,
            screen_effect: None,
            slam: (0, 0),
            last_id: 1000,
        }
    }

    pub fn conversation(&self, name: &str) -> Option<&Conversation> {
        self.conversations.iter().find(|item| item.name == name)
    }

    pub fn current(&self) -> Option<&Conversation> {
        self.conversation(self.selection)
    }

    pub fn select(&mut self, name: &'static str) {
        self.selection = name;
        self.mark(name, |conversation| conversation.unread = 0);
    }

    /// Sends a text of more than spaces.
    pub fn send(&mut self, text: &str, effect: Option<MessageEffect>) -> Next {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        let effect = effect.or_else(|| MessageEffect::automatic(text));
        self.post(Content::Text(text.into()), effect)
    }

    pub fn send_picture(&mut self) -> Next {
        self.post(Content::Picture(self.last_id % 5 + 1), None)
    }

    fn post(&mut self, content: Content, effect: Option<MessageEffect>) -> Next {
        let name = self.selection;
        let id = self.add(name, content, true, effect);
        self.lift(name);
        Some((0.02, Step::Play(name, id)))
    }

    /// Delivered, read, a reaction perhaps, three dots, and a text that takes their place.
    pub fn run(&mut self, step: Step) -> Next {
        match step {
            Step::Play(name, id) => {
                self.play(id);
                Some((0.6, Step::Deliver(name)))
            }
            Step::Deliver(name) => {
                self.mark(name, |talk| talk.receipt = Some(Receipt::Delivered));
                Some((0.8, Step::Read(name)))
            }
            Step::Read(name) => {
                let talk = (self.conversations.iter_mut()).find(|talk| talk.name == name)?;
                let reply = *talk.replies.first()?;
                // The answers go round.
                talk.replies.rotate_left(1);
                talk.receipt = Some(Receipt::Read);
                Some(match reply.reaction {
                    Some(_) => (0.5, Step::React(name, reply)),
                    None => (0.7, Step::Receive(name, reply)),
                })
            }
            Step::React(name, reply) => {
                let messages = &self.conversation(name)?.messages;
                let mine = messages.iter().rev().find(|message| message.is_mine)?.id;
                if let Some(reaction) = reply.reaction {
                    self.react(name, mine, reaction);
                }
                Some((0.7, Step::Receive(name, reply)))
            }
            // Two of your messages in a row get their answers one after the other.
            Step::Receive(name, _) if self.conversation(name)?.is_typing() => Some((0.3, step)),
            Step::Receive(name, reply) => {
                let id = self.add(name, Content::Typing, false, None);
                let wait = 0.9 + reply.text.chars().count() as f64 * 0.03;
                Some((wait, Step::Write(name, id, reply)))
            }
            Step::Write(name, id, reply) => {
                self.change(name, id, |message| {
                    message.content = Content::Text(reply.text.into());
                    message.effect =
                        (reply.effect).or_else(|| MessageEffect::automatic(reply.text));
                });
                self.lift(name);
                if name == self.selection {
                    self.play(id);
                } else {
                    self.mark(name, |talk| talk.unread += 1);
                }
                None
            }
        }
    }

    /// Puts a reaction on a message, or takes the same one off.
    pub fn react(&mut self, name: &str, id: u64, reaction: Reaction) {
        self.change(name, id, |message| {
            message.reaction = (message.reaction != Some(reaction)).then_some(reaction);
        });
        self.reacting = None;
    }

    /// Starts the effect of a message, or plays it again.
    pub fn play(&mut self, id: u64) {
        let message =
            (self.current()).and_then(|talk| talk.messages.iter().find(|message| message.id == id));
        let Some(effect) = message.and_then(|message| message.effect) else {
            return;
        };
        self.change(self.selection, id, |message| message.plays += 1);
        if effect == MessageEffect::Slam {
            self.slam = (id, self.slam.1 + 1);
        }
        if MessageEffect::SCREEN.contains(&effect) {
            let play = self.screen_effect.map_or(0, |(_, play)| play);
            self.screen_effect = Some((effect, play + 1));
        }
    }

    pub fn end_screen_effect(&mut self, play: usize) {
        self.screen_effect.take_if(|(_, now)| *now == play);
    }

    fn add(
        &mut self,
        name: &str,
        content: Content,
        is_mine: bool,
        effect: Option<MessageEffect>,
    ) -> u64 {
        self.last_id += 1;
        let id = self.last_id;
        self.mark(name, |talk| {
            talk.messages.push(Message {
                id,
                content,
                is_mine,
                effect,
                reaction: None,
                plays: 0,
            });
            if is_mine {
                talk.receipt = None;
            }
        });
        id
    }

    /// Moves a conversation to the top of the list.
    fn lift(&mut self, name: &str) {
        if let Some(index) = self.conversations.iter().position(|talk| talk.name == name) {
            self.conversations[index].time = "Now";
            self.conversations[..=index].rotate_right(1);
        }
    }

    fn mark(&mut self, name: &str, change: impl FnOnce(&mut Conversation)) {
        if let Some(talk) = (self.conversations.iter_mut()).find(|talk| talk.name == name) {
            change(talk);
        }
    }

    fn change(&mut self, name: &str, id: u64, change: impl FnOnce(&mut Message)) {
        self.mark(name, |talk| {
            if let Some(message) = (talk.messages.iter_mut()).find(|message| message.id == id) {
                change(message);
            }
        });
    }
}

/// The store of a window, with the animation of each change and the clock for what follows.
#[derive(Clone)]
pub struct Director {
    pub store: State<Store>,
    timers: Timers,
}

impl PartialEq for Director {
    fn eq(&self, other: &Self) -> bool {
        self.store == other.store
    }
}

impl Director {
    pub fn new(store: State<Store>) -> Self {
        Self {
            store,
            timers: Timers::get(),
        }
    }

    /// Changes the store in one animation. Nothing happens once the window is closed.
    pub fn animate<R>(
        &self,
        animation: Animation,
        change: impl FnOnce(&mut Store) -> R,
    ) -> Option<R> {
        let mut store = self.store;
        with_animation(animation, || Some(change(&mut *store.try_write()?)))
    }

    pub fn change(&self, change: impl FnOnce(&mut Store)) {
        let mut store = self.store;
        if let Some(mut store) = store.try_write() {
            change(&mut store);
        }
    }

    pub fn send(&self, text: &str, effect: Option<MessageEffect>) {
        self.post(|store| store.send(text, effect));
    }

    pub fn send_picture(&self) {
        self.post(Store::send_picture);
    }

    fn post(&self, send: impl FnOnce(&mut Store) -> Next) {
        self.follow(self.animate(motion::ARRIVE, send).flatten());
    }

    pub fn after(&self, seconds: f64, act: impl Fn(&Self) + 'static) {
        let director = self.clone();
        (self.timers).after(Duration::from_secs_f64(seconds), move || act(&director));
    }

    pub fn follow(&self, next: Next) {
        let Some((seconds, step)) = next else { return };
        self.after(seconds, move |director| {
            let mut store = director.store;
            let next = match step.animation() {
                Some(animation) => director.animate(animation, |store| store.run(step)),
                None => store.try_write().map(|mut store| store.run(step)),
            };
            director.follow(next.flatten());
        });
    }
}

fn samples() -> Vec<Conversation> {
    use Reaction::{Heart, Laugh, Like};
    let mut id = 0;
    let mut message = |content, is_mine, reaction| {
        id += 1;
        Message {
            id,
            content,
            is_mine,
            effect: None,
            reaction,
            plays: 0,
        }
    };
    let mut says = |text: &str, is_mine, reaction| match text.parse() {
        Ok(picture) => message(Content::Picture(picture), is_mine, reaction),
        Err(_) => message(Content::Text(text.into()), is_mine, reaction),
    };
    let reply = |text, reaction, effect| Reply {
        text,
        reaction,
        effect,
    };
    let talk = |name, time, messages, replies| Conversation {
        name,
        time,
        messages,
        replies,
        unread: 0,
        receipt: None,
    };
    vec![
        talk(
            "Mara Okafor",
            "9:41",
            vec![
                says("Are you still awake?", false, None),
                says("Barely. Why?", true, None),
                says("Look at what the lake is doing.", false, None),
                says("5", false, None),
                says("Oh wow.", true, None),
                says("I am putting my boots on.", true, Some(Heart)),
                says(
                    "Bring the small boat. And something warm to drink.",
                    false,
                    None,
                ),
            ],
            vec![
                reply(
                    "Perfect. I will be at the pier in ten minutes.",
                    Some(Like),
                    None,
                ),
                reply("Ha! You always say that.", None, None),
                reply(
                    "Congratulations, you just talked me into it.",
                    Some(Laugh),
                    None,
                ),
                reply("Now I am wide awake.", None, Some(MessageEffect::Shake)),
                reply(
                    "Do not forget the lamp this time!",
                    None,
                    Some(MessageEffect::Slam),
                ),
            ],
        ),
        talk(
            "Jonas Berg",
            "8:15",
            vec![
                says("No ferry until noon, they say.", false, None),
                says("Then we walk around the bay.", true, None),
                says("Eleven kilometres. Deal.", false, None),
            ],
            vec![
                reply("I will pack bread and cheese.", Some(Like), None),
                reply("Weather looks fine until four.", None, None),
            ],
        ),
        talk(
            "Quinn Dahl",
            "Yesterday",
            vec![
                says("Did the glue hold?", false, None),
                says("It held. The chair did not.", true, Some(Laugh)),
                says("One thing at a time.", false, None),
            ],
            vec![
                reply("I still have clamps if you need them.", None, None),
                reply("Send me a picture when it stands.", None, None),
            ],
        ),
        talk(
            "Ines Lindgren",
            "Yesterday",
            vec![
                says("Choir moves to Thursday, half past six.", false, None),
                says("Thursday works for me.", true, None),
            ],
            vec![reply(
                "See you there. Bring your folder!",
                Some(Heart),
                None,
            )],
        ),
        talk(
            "Hugo Castillo",
            "Sunday",
            vec![
                says("Your plant is alive. I checked twice.", false, None),
                says("3", false, None),
                says("You are a hero.", true, None),
            ],
            vec![reply(
                "It has a new leaf. I named it Otto.",
                Some(Heart),
                None,
            )],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs everything that follows and says how long it takes.
    fn finish(store: &mut Store, mut next: Next) -> f64 {
        let mut time = 0.0;
        while let Some((seconds, step)) = next {
            time += seconds;
            next = store.run(step);
        }
        time
    }

    #[test]
    fn a_text_is_read_and_answered() {
        let mut store = Store::new();
        let count = store.current().unwrap().messages.len();
        assert_eq!(store.send("  ", None), None);
        assert_eq!(store.current().unwrap().messages.len(), count);
        let next = store.send(" Hello ", Some(MessageEffect::Slam));
        let time = finish(&mut store, next);
        let answer = "Perfect. I will be at the pier in ten minutes.";
        assert!((time - (0.02 + 0.6 + 0.8 + 0.5 + 0.7 + 0.9 + 46.0 * 0.03)).abs() < 1e-9);
        let talk = store.current().unwrap();
        assert_eq!(talk.receipt, Some(Receipt::Read));
        assert_eq!(talk.messages.len(), count + 2);
        let [.., mine, theirs] = &talk.messages[..] else {
            unreachable!()
        };
        assert_eq!((mine.summary(), mine.plays), ("Hello", 1));
        // The answer brought a reaction to what you sent.
        assert_eq!(mine.reaction, Some(Reaction::Like));
        assert_eq!(theirs.summary(), answer);
        assert_eq!(store.slam, (mine.id, 1));
    }

    #[test]
    fn a_message_elsewhere_comes_to_the_top_unread() {
        let mut store = Store::new();
        finish(&mut store, Some((2.5, INTERRUPTION)));
        assert_eq!(store.conversations[0].name, "Jonas Berg");
        assert_eq!(store.conversations[0].unread, 1);
        assert_eq!(store.conversations[1].name, "Mara Okafor");
        store.select("Jonas Berg");
        assert_eq!(store.conversations[0].unread, 0);
    }

    #[test]
    fn answers_wait_for_each_other() {
        let mut store = Store::new();
        let reply = store.current().unwrap().replies[1];
        let name = store.selection;
        store.run(Step::Receive(name, reply));
        let count = store.current().unwrap().messages.len();
        let second = Step::Receive(name, reply);
        assert_eq!(store.run(second), Some((0.3, second)));
        assert_eq!(store.current().unwrap().messages.len(), count);
    }

    #[test]
    fn words_bring_their_effect() {
        let effect = MessageEffect::automatic("CONGRATULATIONS to you both");
        assert_eq!(effect, Some(MessageEffect::Confetti));
        assert_eq!(MessageEffect::automatic("Hello"), None);
        assert_eq!(
            MessageEffect::named("invisibleInk"),
            Some(MessageEffect::InvisibleInk)
        );
    }

    #[test]
    fn the_same_reaction_comes_off_and_a_screen_effect_ends_once() {
        let mut store = Store::new();
        store.react("Mara Okafor", 6, Reaction::Heart);
        assert_eq!(store.current().unwrap().messages[5].reaction, None);
        let next = store.send("Happy new year!", None);
        store.run(next.unwrap().1);
        store.play(1001);
        assert_eq!(store.screen_effect, Some((MessageEffect::Fireworks, 2)));
        store.end_screen_effect(1);
        assert!(store.screen_effect.is_some());
        store.end_screen_effect(2);
        assert!(store.screen_effect.is_none());
    }
}
