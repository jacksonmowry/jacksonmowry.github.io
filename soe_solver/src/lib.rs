pub fn solve(matrix: &mut Vec<Vec<f64>>, augmented_cols: usize) {
    let mut r = 0usize;

    for c in 0..matrix[0].len() - augmented_cols {
        let pivot = matrix
            .iter()
            .map(|row| row[c])
            .enumerate()
            .skip(r)
            .max_by(|(_aidx, aval), (_bidx, bval)| aval.abs().total_cmp(&bval.abs()))
            .map(|(idx, _val)| idx)
            .unwrap();

        if matrix[pivot][c].abs() < 1e-9 {
            continue;
        }

        matrix.swap(r, pivot);

        let divisor = matrix[r][c];
        for i in 0..matrix[r].len() {
            matrix[r][i] /= divisor;
        }

        for i in 0..matrix.len() {
            if i == r {
                continue;
            }

            let factor = matrix[i][c];
            if factor != 0. {
                for j in 0..matrix[i].len() {
                    matrix[i][j] -= factor * matrix[r][j];
                }
            }
        }

        r += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let mut matrix = vec![
            vec![2., -1., 0., 0., 20., 10.],
            vec![0., 1., -1., 0., 3., 1.],
            vec![-1., 0., 2., 0., 26., 14.],
            vec![-1., 0., 0., 1., -2., 3.],
        ];
        solve(&mut matrix, 2);

        assert_eq!(matrix[0], vec![1., 0., 0., 0., 24., 12.]);
        assert_eq!(matrix[1], vec![0., 1., 0., 0., 28., 14.]);
        assert_eq!(matrix[2], vec![0., 0., 1., 0., 25., 13.]);
        assert_eq!(matrix[3], vec![0., 0., 0., 1., 22., 15.]);
    }
}
