use itertools::iproduct;

type Board = Vec<Vec<u8>>;

const DIRECTIONS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

fn parse(input: &str) -> Board {
    input.lines().map(|line| line.bytes().collect()).collect()
}

fn positions(board: &Board) -> impl Iterator<Item = (isize, isize)> {
    iproduct!(0..board.len() as isize, 0..board[0].len() as isize)
}

fn neighbors((r, c): (isize, isize)) -> [(isize, isize); 4] {
    DIRECTIONS.map(|(dr, dc)| (r + dr, c + dc))
}

fn tile(board: &Board, (r, c): (isize, isize)) -> u8 {
    board
        .get(r as usize)
        .and_then(|row| row.get(c as usize))
        .copied()
        .unwrap_or(b'#')
}

fn connects(tile: u8, direction: (isize, isize)) -> bool {
    match direction {
        (-1, 0) => b"|LJ",
        (1, 0) => b"|F7",
        (0, -1) => b"-7J",
        _ => b"-FL",
    }
    .contains(&tile)
}

fn fitting(board: &Board, (r, c): (isize, isize)) -> Vec<u8> {
    "|-F7LJ"
        .bytes()
        .filter(|&shape| {
            DIRECTIONS.iter().all(|&(dr, dc)| {
                let neighbor = tile(board, (r + dr, c + dc));
                neighbor == b'.' || connects(shape, (dr, dc)) == connects(neighbor, (-dr, -dc))
            })
        })
        .collect()
}

fn closes_loop(board: &Board, start: (isize, isize)) -> bool {
    std::iter::successors(Some((start, start)), |&(from, at)| {
        DIRECTIONS
            .iter()
            .filter(|&&direction| connects(tile(board, at), direction))
            .map(|&(dr, dc)| (at, (at.0 + dr, at.1 + dc)))
            .find(|&(_, next)| next != from)
    })
    .skip(1)
    .any(|(_, at)| at == start)
}

fn repair(mut board: Board, mut pending: Vec<(isize, isize)>) -> Option<Board> {
    while let Some((r, c)) = pending.pop() {
        if tile(&board, (r, c)) == b'.' {
            match fitting(&board, (r, c))[..] {
                [] => return None,
                [shape] => {
                    board[r as usize][c as usize] = shape;
                    if closes_loop(&board, (r, c)) && board.iter().any(|row| row.contains(&b'.')) {
                        return None;
                    }
                    pending.extend(neighbors((r, c)));
                }
                _ => {}
            }
        }
    }
    Some(board)
}

fn solve(board: Board) -> Option<Board> {
    let Some((r, c)) = positions(&board).find(|&pos| tile(&board, pos) == b'.') else {
        return Some(board);
    };
    fitting(&board, (r, c)).into_iter().find_map(|shape| {
        let mut guess = board.clone();
        guess[r as usize][c as usize] = shape;
        solve(repair(guess, neighbors((r, c)).to_vec())?)
    })
}

fn print_time(board: &Board) -> isize {
    positions(board)
        .filter_map(|(r, c)| {
            let index = "|-F7LJ".find(tile(board, (r, c)) as char)?;
            Some([2, 3, 5, 7, 11, 13][index] * (1 + r + 1000 * c))
        })
        .sum()
}

fn main() {
    let input = std::fs::read_to_string("inputs/day09.txt").unwrap();
    let board = parse(&input);
    let pending = positions(&board).collect();
    let board = repair(board, pending).unwrap();
    println!("Part 1: {}", print_time(&board));
    println!("Part 2: {}", print_time(&solve(board).unwrap()));
}
