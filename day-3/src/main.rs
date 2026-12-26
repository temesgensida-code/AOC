fn main() {
    let input = include_str!("input.txt");

    let bool_matrix: Vec<Vec<bool>> = input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect())
        .collect();

    struct Matrix {
        data: Vec<Vec<bool>>,
    }

    impl Matrix {
        fn new(data: Vec<Vec<bool>>) -> Self {
            Matrix { data }
        }

        // Change 2: Return all '#' coordinates to the right on the same row
        fn find_all_true_in_row(&self, row: usize, col: usize) -> Vec<(usize, usize)> {
            let mut trues = Vec::new();
            for c in (col + 1)..self.data[row].len() {
                if self.data[row][c] {
                    trues.push((row, c));
                }
            }
            trues
        }

        fn count_squares(&self) -> usize {
            let mut counter = 0;

            for row in 0..self.data.len() {
                for col in 0..self.data[row].len() {
                    if self.data[row][col] {
                        let next_trues = self.find_all_true_in_row(row, col);

                        // Change 1: Check bottom-left (row + side, col) and bottom-right (row + side, y)
                        let valid = |(x, y): (usize, usize)| -> bool {
                            let side = y - col;
                            let bottom_left = self
                                .data
                                .get(x + side)
                                .and_then(|r| r.get(col))
                                .copied()
                                .unwrap_or(false);
                            let bottom_right = self
                                .data
                                .get(x + side)
                                .and_then(|r| r.get(y))
                                .copied()
                                .unwrap_or(false);

                            bottom_left && bottom_right
                        };

                        for next_true in next_trues {
                            if valid(next_true) {
                                counter += 1;
                            }
                        }
                    }
                }
            }

            counter
        }
    }

    println!(
        "The number of squares is: {}",
        Matrix::new(bool_matrix).count_squares()
    );
}
