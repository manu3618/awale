mod board;
use board::Board;

// TODO: CLI to set computers if needed


fn main() {
    let b = Board::new(4);
    println!("{b}");
    // TODO:
    // loop until someone win:
    //
    // - player zero
    //      - ask player if not computer
    //      - autoplay otherwise
    // - check winner
    // - player one
    //      - ask player if not computer
    //      - autoplay otherwise
    // - check winner
    //
}
