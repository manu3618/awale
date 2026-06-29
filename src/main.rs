mod board;
use std::{fmt, io};

use board::{Board, Strategy};
use clap::{Parser, ValueEnum};

#[derive(Default, Debug, Clone, ValueEnum)]
enum Player {
    #[default]
    Human,
    Computer,
}

impl fmt::Display for Player {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Player::Human => write!(f, "human"),
            Player::Computer => write!(f, "computer"),
        }
    }
}

/// Mancala/Awale board game
///
/// TODO: add a long description
#[derive(Parser, Debug)]
#[command(version, about, long_about)]
struct Args {
    /// Top player set to human or computer
    #[arg(long, default_value_t=Default::default())]
    top_player: Player,

    /// Bottom player set to human or computer
    #[arg(long, default_value_t=Player::Human.into())]
    bottom_player: Player,

    /// Computer strategy (ignored if no computer player)
    #[arg(short, long, default_value_t=Default::default())]
    strategy: Strategy,
}

fn main() {
    let args = Args::parse();
    let mut player = 0;
    let strategy = args.strategy;
    let mut b = Board::new(4);
    while !b.is_finished(player) {
        loop {
            println!("\n{b}\n");
            println!("player {}:", player);
            let humanity = match player {
                0 => args.top_player.clone(),
                1 => args.bottom_player.clone(),
                _ => unreachable!(),
            };
            let next_move = match humanity {
                Player::Computer => b.autoplay(player, strategy.clone()).1,
                Player::Human => {
                    let mut answer = String::new();

                    match io::stdin().read_line(&mut answer) {
                        Ok(_) => {}
                        Err(_) => {
                            println!("failed to parse line");
                            continue;
                        }
                    }

                    answer = answer.trim().into();
                    match answer.parse() {
                        Ok(a) => a,
                        Err(_) => {
                            println!("failed to parse integer");
                            continue;
                        }
                    }
                }
            };
            println!("playing {}", next_move);

            if b.play(player, next_move).is_ok() {
                break;
            } else {
                println!("invalid move");
            }
        }
        player = if player == 0 { 1 } else { 0 };
    }
    println!("end of game");
    println!("\n{b}\n");
}
