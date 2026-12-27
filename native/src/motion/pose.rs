#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pose {
    Idle,
    Walk,
    Run,
    Sniff,
    Sit,
    Left,
    Right,
    Both,
    Yarn,
    Roll,
    Lie,
    Sleep,
    Stretch,
    Meow,
    Purr,
    Dizzy,
    Creep,
    Trot,
    Sprint,
    Brake,
    Pivot,
    Groom,
    Loading,
    Wake,
}

pub struct Clip {
    pub frames: u32,
    pub seconds: f64,
    pub looping: bool,
}

impl Pose {
    pub fn name(self) -> &'static str {
        match self {
            Pose::Idle => "idle",
            Pose::Walk => "walk",
            Pose::Run => "run",
            Pose::Sniff => "sniff",
            Pose::Sit => "sit",
            Pose::Left => "left",
            Pose::Right => "right",
            Pose::Both => "both",
            Pose::Yarn => "yarn",
            Pose::Roll => "roll",
            Pose::Lie => "lie",
            Pose::Sleep => "sleep",
            Pose::Stretch => "stretch",
            Pose::Meow => "meow",
            Pose::Purr => "purr",
            Pose::Dizzy => "dizzy",
            Pose::Creep => "creep",
            Pose::Trot => "trot",
            Pose::Sprint => "sprint",
            Pose::Brake => "brake",
            Pose::Pivot => "pivot",
            Pose::Groom => "groom",
            Pose::Loading => "loading",
            Pose::Wake => "wake",
        }
    }

    pub fn clip(self) -> Clip {
        let (frames, seconds, looping) = match self {
            Pose::Creep => (24, 1.32, true),
            Pose::Trot => (16, 0.55, true),
            Pose::Sprint => (12, 0.32, true),
            Pose::Brake => (12, 0.32, false),
            Pose::Pivot => (12, 0.27, false),
            Pose::Groom => (192, 9.6, false),
            Pose::Idle => (32, 4.0, true),
            Pose::Loading => (32, 3.2, true),
            Pose::Wake => (42, 2.8, false),
            Pose::Walk => (16, 0.72, true),
            Pose::Run => (12, 0.44, true),
            Pose::Sniff => (20, 1.05, false),
            Pose::Left | Pose::Right => (16, 0.42, false),
            Pose::Both => (20, 0.52, false),
            Pose::Yarn => (16, 0.72, true),
            Pose::Roll => (24, 0.64, true),
            Pose::Sleep => (32, 3.6, true),
            Pose::Stretch => (24, 2.8, true),
            Pose::Meow => (28, 1.1, false),
            Pose::Dizzy => (48, 3.6, false),
            Pose::Sit => (32, 4.0, true),
            Pose::Purr => (40, 2.6, false),
            Pose::Lie => (32, 2.1, false),
        };
        Clip {
            frames,
            seconds,
            looping,
        }
    }

    pub fn is_gait(self) -> bool {
        matches!(
            self,
            Pose::Creep | Pose::Walk | Pose::Trot | Pose::Run | Pose::Sprint
        )
    }

    /// Poses with one sheet per eighth-turn of yaw.
    pub fn directional(self) -> bool {
        self.is_gait() || matches!(self, Pose::Idle | Pose::Brake | Pose::Pivot)
    }

    pub fn mirror_exempt(self) -> bool {
        matches!(self, Pose::Left | Pose::Right | Pose::Both | Pose::Meow)
    }
}