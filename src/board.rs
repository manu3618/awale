use std::fmt;

use clap::ValueEnum;

#[derive(Default, Clone, Debug, ValueEnum)]
pub(crate) enum Strategy {
    /// first available move
    First,
    #[default]
    /// a move that maximize the capture for only one turn
    One,
}

impl fmt::Display for Strategy {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Strategy::First => write!(f, "first"),
            Strategy::One => write!(f, "one"),
        }
    }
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

#[derive(Debug, Clone)]
pub(crate) struct IllegalMove;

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

    pub(crate) fn play(
        &mut self,
        player: usize,
        space: usize,
    ) -> Result<(usize, usize), IllegalMove> {
        let final_position = if self.is_valid_move(player, space) {
            self.sow(player, space).unwrap()
        } else {
            return Err(IllegalMove);
        };

        let mut b = self.clone();
        match b.get_seeds(player, final_position) {
            Ok(0) => match player {
                // nourishement rule
                0 => {
                    if b.player1.into_iter().sum::<u32>() == 0 {
                        return Err(IllegalMove);
                    }
                }
                1 => {
                    if b.player0.into_iter().sum::<u32>() == 0 {
                        return Err(IllegalMove);
                    }
                }
                _ => unreachable!(),
            },
            Ok(_) => match player {
                0 => {
                    if b.player1.into_iter().sum::<u32>() == 0 {
                        // Don't starve adversary, sow but don't collect
                        return Ok(final_position);
                    }
                }
                1 => {
                    if b.player0.into_iter().sum::<u32>() == 0 {
                        // Don't starve adversary, sow but don't collect
                        return Ok(final_position);
                    }
                }
                _ => unreachable!(),
            },
            Err(_) => return Err(IllegalMove),
        }

        let _ = self.get_seeds(player, final_position);
        Ok(final_position)
    }

    /// Sow
    /// return the final position
    fn sow(&mut self, player: usize, space: usize) -> Result<(usize, usize), IllegalMove> {
        let mut next_spaces = vec![(player, space)];
        let to_sow = match self.get(player, space) {
            None | Some(0) => return Err(IllegalMove),
            Some(c) => c,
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
        Ok(last_space)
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

    /// get a move for player player
    pub(crate) fn autoplay(&mut self, player: usize, strategy: Strategy) -> (usize, usize) {
        match strategy {
            Strategy::First => self.auto_first(player),
            Strategy::One => self.auto_one(player),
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
            .filter_map(|s| {
                let mut b = self.clone();
                match b.sow(player, s) {
                    Ok(_) => {
                        if player == 0 {
                            Some((s, b.capture0))
                        } else if player == 1 {
                            Some((s, b.capture1))
                        } else {
                            unreachable!()
                        }
                    }
                    Err(_) => None,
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

    /// Check some validity rules
    fn is_valid_move(&self, player: usize, space: usize) -> bool {
        match self.get(player, space) {
            None | Some(0) => return false,
            Some(_) => {}
        }

        let mut b = self.clone();
        match b.sow(player, space) {
            Ok(_) => {}
            Err(_) => return false,
        }

        // nourrishment rule implemented in method `play()`
        // match player {
        //     0 => b.player1.into_iter().sum::<u32>() > 0,
        //     1 => b.player0.into_iter().sum::<u32>() > 0,
        //     _ => unreachable!()
        // }

        true
    }

    pub(crate) fn is_finished(&mut self, active_player: usize) -> bool {
        if self.capture0.max(self.capture1) >= 25 {
            return true;
        }
        let validity = (0..self.player0.len()).any(|x| {
            let mut b = self.clone();
            match b.sow(active_player, x) {
                Ok(_) => true,
                Err(_) => false,
            }
        });
        if !validity {
            self.last_move(active_player)
        }
        !validity
    }

    /// if there is no valid move for the active player and this triggered the end of the gale,
    /// the other player gain all remaining seeds
    fn last_move(&mut self, active_player: usize) {
        let captures = (0..self.player0.len())
            .map(|x| {
                let c = self.get(active_player, x).unwrap();
                let _ = self.set(active_player, x, 0);
                c
            })
            .sum::<u32>();
        match active_player {
            0 => self.capture1 += captures,
            1 => self.capture0 += captures,
            _ => unreachable!(),
        }
    }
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
