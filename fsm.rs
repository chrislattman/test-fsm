use std::marker::PhantomData;
use std::thread;
use std::time::{Duration, Instant};

struct Red;
struct Yellow;
struct Green;

trait StateConfig {
    const DURATION: Duration;
    const NAME: &'static str;
}

impl StateConfig for Red {
    const DURATION: Duration = Duration::from_secs(5);
    const NAME: &'static str = "RED";
}

impl StateConfig for Green {
    const DURATION: Duration = Duration::from_secs(5);
    const NAME: &'static str = "GREEN";
}

impl StateConfig for Yellow {
    const DURATION: Duration = Duration::from_secs(1);
    const NAME: &'static str = "YELLOW";
}

struct TrafficLight<State> {
    _state: PhantomData<State>,
}

impl<S: StateConfig> TrafficLight<S> {
    fn duration(&self) -> Duration {
        S::DURATION
    }

    fn name(&self) -> &'static str {
        S::NAME
    }
}

impl TrafficLight<Red> {
    fn new() -> Self {
        TrafficLight {
            _state: PhantomData,
        }
    }

    fn green(self) -> TrafficLight<Green> {
        TrafficLight {
            _state: PhantomData,
        }
    }
}

impl TrafficLight<Green> {
    fn yellow(self) -> TrafficLight<Yellow> {
        TrafficLight {
            _state: PhantomData,
        }
    }
}

impl TrafficLight<Yellow> {
    fn red(self) -> TrafficLight<Red> {
        TrafficLight {
            _state: PhantomData,
        }
    }
}

enum CurrentLight {
    Red(TrafficLight<Red>),
    Green(TrafficLight<Green>),
    Yellow(TrafficLight<Yellow>),
}

impl CurrentLight {
    fn next(self) -> Self {
        match self {
            CurrentLight::Red(light) => CurrentLight::Green(light.green()),
            CurrentLight::Green(light) => CurrentLight::Yellow(light.yellow()),
            CurrentLight::Yellow(light) => CurrentLight::Red(light.red()),
        }
    }

    fn duration(&self) -> Duration {
        match self {
            CurrentLight::Red(light) => light.duration(),
            CurrentLight::Green(light) => light.duration(),
            CurrentLight::Yellow(light) => light.duration(),
        }
    }

    fn display(&self) -> &'static str {
        match self {
            CurrentLight::Red(light) => light.name(),
            CurrentLight::Green(light) => light.name(),
            CurrentLight::Yellow(light) => light.name(),
        }
    }
}

fn main() {
    let mut light = CurrentLight::Red(TrafficLight::<Red>::new());
    let mut state_timer = Instant::now();
    println!("Initial state: {}", light.display());

    loop {
        let deadline = state_timer + light.duration();
        let now = Instant::now();
        if now >= deadline {
            // Advance by exactly the state's duration (resetting to
            // Instant::now() would add each wake-up delay as drift)
            state_timer = deadline;
            light = light.next();
            println!("Transitioned to: {}", light.display());
        } else {
            // Sleep until the deadline instead of spinning at 100% CPU
            thread::sleep(deadline - now);
        }
    }
}
