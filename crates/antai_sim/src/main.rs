use antai_core::{HeroInput, Simulation, TICKS_PER_SECOND};
use std::io::{self, Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let seed = args.next().map(|arg| arg.parse()).transpose()?.unwrap_or(0);
    let ticks = args
        .next()
        .map(|arg| arg.parse())
        .transpose()?
        .unwrap_or(u64::from(TICKS_PER_SECOND));
    if args.next().is_some() {
        return Err("usage: antai_sim [seed] [ticks]".into());
    }
    let mut simulation = Simulation::new(seed);
    for _ in 0..ticks {
        simulation.step(HeroInput::default());
    }
    writeln!(
        io::stdout().lock(),
        "seed={} tick={}",
        simulation.seed,
        simulation.tick
    )?;
    Ok(())
}
