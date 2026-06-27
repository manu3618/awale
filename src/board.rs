use std::fmt;

#[derive(Default, Clone, Debug)]
enum Strategy {
    #[default]
    /// first available move
    First,
    /// a move that maximize the capture for only one turn
    One,
}

#[derive(Clone, Debug)]
pub struct Board {
    /// Part of  the board in the player0 side
    player0: Vec<u32>,
    /// Part of the board in the player1 side
    player1: Vec<u32>,
    capture0: u32,
    capture1: u32,
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(
            f,
            " {}",
            (0..self.player0.len())
                .map(|c| format!("{c:^3}"))
                .collect::<Vec<_>>()
                .join(" ")
        )?;

        write!(
            f,
            "|{}|",
            self.player0
                .iter()
                .map(|c| format!("{c:^3}"))
                .collect::<Vec<_>>()
                .join("|")
        )?;
        writeln!(f, "|  {} (player 0)", self.capture0)?;
        write!(
            f,
            "|{}|",
            self.player1
                .iter()
                .map(|c| format!("{c:^3}"))
                .collect::<Vec<_>>()
                .join("|")
        )?;
        write!(f, "|  {} (player 1)", self.capture1)
    }
}

struct IllegalMove;

impl Board {
    /// New board with init_value in each space.
    pub(crate) fn new(init_value: u32) -> Self {
        let length = 6;
        Self {
            player0: [init_value].repeat(length),
            player1: [init_value].repeat(length),
            capture0: 0,
            capture1: 0,
        }
    }

    /// Get next space in the correct order (counter clockwise)
    ///
    /// Spaces are defined by (player,  space)
    fn next_space(&self, player: usize, space: usize) -> Option<(usize, usize)> {
        let length = self.player0.len();
        match (player, space) {
            (0, 0) => Some((1, 0)),
            (1, c) if c == length - 1 => Some((0, length - 1)),
            (0, c) if c < length => Some((0, c - 1)),
            (1, c) if c < length => Some((1, c + 1)),
            _ => None,
        }
    }

    fn previous_space(&self, player: usize, space: usize) -> Option<(usize, usize)> {
        let length = self.player0.len();
        match (player, space) {
            (1, 0) => Some((0, 0)),
            (0, c) if c == length - 1 => Some((1, length - 1)),
            (0, c) if c < length => Some((0, c + 1)),
            (1, c) if c < length => Some((1, c - 1)),
            _ => None,
        }
    }

    fn get(&self, player: usize, space: usize) -> Option<u32> {
        if player == 0 {
            self.player0.get(space).copied()
        } else if player == 1 {
            self.player1.get(space).copied()
        } else {
            None
        }
    }

    fn set(&mut self, player: usize, space: usize, value: u32) -> Result<(), IllegalMove> {
        if space > self.player0.len() {
            return Err(IllegalMove);
        }
        if player == 0 {
            self.player0[space] = value;
            Ok(())
        } else if player == 1 {
            self.player1[space] = value;
            Ok(())
        } else {
            Err(IllegalMove)
        }
    }

    fn sow(&mut self, player: usize, space: usize) -> Result<(), IllegalMove> {
        let mut next_spaces = vec![(player, space)];
        let to_sow = match self.get(player, space) {
            Some(c) => c,
            None => return Err(IllegalMove),
        };

        for _ in 0..2 * to_sow {
            let last_space = next_spaces
                .last()
                .expect("contain at least initial position");
            next_spaces.push(
                self.next_space(last_space.0, last_space.1)
                    .expect("checks done just before"),
            )
        }

        self.set(player, space, 0)?;
        let mut last_space = (0, 0);
        for (p, s) in next_spaces
            .iter()
            .filter(|&x| x != &(player, space))
            .take(to_sow as usize)
        {
            self.set(*p, *s, self.get(*p, *s).unwrap() + 1)?;
            last_space = (*p, *s);
        }
        let _ = self.get_seeds(player, last_space);
        Ok(())
    }

    /// get seeds if player `player` ends its turn at space `space`.
    /// Return the number of seeds taken.
    fn get_seeds(&mut self, player: usize, space: (usize, usize)) -> Result<u32, IllegalMove> {
        if space.0 == player {
            return Ok(0);
        }
        if self.get(space.0, space.1) == Some(0) {
            return Err(IllegalMove);
        }

        let mut cur_space = space;
        let mut result = 0;
        while let Some(s) = self.get(cur_space.0, cur_space.1)
            && (s == 2 || s == 3)
        {
            match player {
                p if p == space.0 => return Ok(0),
                0 => self.capture0 += s,
                1 => self.capture1 += s,
                _ => unreachable!(),
            }
            let _ = self.set(cur_space.0, cur_space.1, 0);
            cur_space = self.previous_space(cur_space.0, cur_space.1).unwrap();
            result += s;
        }
        Ok(result)
    }

    /// play a move for player player
    fn autoplay(&mut self, player: usize, strategy: Strategy) {
        match strategy {
            Strategy::First => {
                let m = self.auto_first(player);
                let _ = self.sow(m.0, m.1);
            }
            Strategy::One => todo!(),
        }
    }

    fn auto_first(&self, player: usize) -> (usize, usize) {
        for s in 0..self.player0.len() {
            let mut b = self.clone();
            if b.sow(player, s).is_ok() {
                return (player, s);
            }
        }
        unreachable!()
    }

    fn auto_one(&self, player: usize) -> (usize, usize) {
        let scores: Vec<(usize, u32)> = (0..self.player0.len())
            .map(|s| {
                let mut b = self.clone();
                let _ = b.sow(player, s);
                if player == 0 {
                    (s, b.capture0)
                } else if player == 1 {
                    (s, b.capture1)
                } else {
                    unreachable!()
                }
            })
            .collect();
        let s = scores
            .iter()
            .max_by(|(_, a), (_, b)| a.cmp(b))
            .map(|(idx, _)| idx)
            .copied()
            .unwrap();
        (player, s)
    }

    // TODO:
    // * nourishment rule: A player must play so that the adversary is able to play again after
    // * all seeds: if a move capture all seeds from adversary, then no seeds are taken (yet, seeds
    // are sowed)
    // * end of game:
    //      - 25 seeds captured
    //      - no valid move for the active player (the other one gain all remaining seeds)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_space() {
        let board = Board::new(0);
        assert_eq!(board.next_space(0, 4), Some((0, 3)));
        assert_eq!(board.next_space(1, 4), Some((1, 5)));
    }

    #[test]
    fn sow_few() {
        let mut board = Board::new(0);
        let _ = board.set(0, 0, 1);
        let _ = board.sow(0, 0);
        assert_eq!(board.get(0, 0), Some(0));
        assert_eq!(board.get(1, 0), Some(1));
    }

    #[test]
    fn sow_many() {
        let mut board = Board::new(0);
        let _ = board.set(1, 4, 32);
        let _ = board.sow(0, 0);
        assert_eq!(board.get(0, 0).unwrap(), 0);
        assert_eq!(board.get(1, 4).unwrap(), 32);
        eprintln!("{board}");

        let _ = board.sow(1, 4);
        assert_eq!(board.get(1, 4).unwrap(), 0);
        assert_eq!(board.get(1, 5).unwrap(), 3);
        eprintln!("{board}");

        let _ = board.sow(1, 4);
        assert_eq!(board.get(1, 4).unwrap(), 0);
        assert_eq!(board.get(1, 5).unwrap(), 0);
        eprintln!("{board}");

        let _ = board.sow(1, 5);
        assert_eq!(board.get(1, 5).unwrap(), 0);
        assert_eq!(board.get(0, 5).unwrap(), 0);
        assert_eq!(board.get(0, 4).unwrap(), 0);
        assert_eq!(board.get(0, 3).unwrap(), 0);
        assert_eq!(board.get(0, 2).unwrap(), 0);
        assert_eq!(board.get(0, 1).unwrap(), 0);
        assert_eq!(board.get(0, 0).unwrap(), 0);
        assert_eq!(board.get(1, 0).unwrap(), 3);
        eprintln!("{board}");
    }

    #[test]
    fn get_seeds() {
        let mut board = Board::new(2);
        let _ = board.sow(0, 0);
        eprintln!("{board}");
        assert_eq!(board.get(0, 0).unwrap(), 0);
        assert_eq!(board.get(1, 1).unwrap(), 0);
        assert_eq!(board.get(1, 0).unwrap(), 0);
        assert_eq!(board.capture0, 6);
    }
}
