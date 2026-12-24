use super::constants::{LEVEL_COLS, LEVEL_ROWS};

pub fn build_level_1_1() -> Vec<Vec<char>> {
    let cols = LEVEL_COLS as usize;
    let rows = LEVEL_ROWS as usize;
    let mut g: Vec<Vec<char>> = (0..rows).map(|_| vec![' '; cols]).collect();

    for c in 0..cols {
        g[13][c] = 'G';
    }
    for c in 84..86 {
        g[13][c] = ' ';
    }
    for c in 124..126 {
        g[13][c] = ' ';
    }

    g[12][1] = 'M';
    // 开局一颗橡果能打中第一只龟，后面留一段直路练习扔壳连击。
    for c in [10, 43, 70, 116] {
        g[12][c] = 'k';
    }
    for c in [17usize, 21, 28, 50, 52, 61, 80, 94, 110, 121] {
        g[12][c] = 'g';
    }
    for top in [66usize, 76, 89, 96] {
        g[12][top] = 'p';
        g[12][top + 1] = 'p';
        g[11][top] = 'p';
        g[11][top + 1] = 'p';
    }
    g[12][146] = 'C';
    g[11][25] = 'f';
    g[11][91] = 'f';
    g[8][5..=7].fill('o');
    g[9][36..=40].fill('o');
    g[9][83..=86].fill('o');
    g[9][123..=126].fill('o');

    g[9][5] = 'Q';
    g[9][7] = 'U';
    g[10][30] = 'Q';
    g[10][36] = 'B';
    g[10][38] = 'U';
    g[10][40] = 'B';
    g[10][101] = 'B';
    g[10][103] = 'U';
    g[10][105] = 'B';

    for step in 0..6 {
        for row in &mut g[12 - step..13] {
            row[129 + step] = 'S';
        }
    }

    g[7][138] = 'F';

    g
}

pub fn build_level_1_2() -> Vec<Vec<char>> {
    let cols = LEVEL_COLS as usize;
    let rows = LEVEL_ROWS as usize;
    let mut g: Vec<Vec<char>> = (0..rows).map(|_| vec![' '; cols]).collect();

    for c in 0..cols {
        g[13][c] = 'G';
    }
    for c in 0..145 {
        g[0][c] = 'B';
        g[1][c] = 'B';
    }

    g[12][1] = 'M';

    g[11][8] = 'f';
    g[11][76] = 'f';
    g[8][20..=24].fill('o');
    g[8][50..=54].fill('o');
    g[8][86..=90].fill('o');
    for c in [27, 41, 46, 66, 93, 112, 127] {
        g[12][c] = 'g';
    }
    g[9][20] = 'Q';
    g[9][24] = 'U';
    g[9][50] = 'B';
    g[9][52] = 'Q';
    g[9][54] = 'B';
    g[9][86] = 'B';
    g[9][88] = '*';
    g[9][90] = 'B';

    for &c in [16usize, 36, 60, 90, 120].iter() {
        g[12][c] = 'k';
    }

    for &top in [70usize, 100].iter() {
        g[12][top] = 'p';
        g[12][top + 1] = 'p';
        g[11][top] = 'p';
        g[11][top + 1] = 'p';
    }

    g[7][148] = 'F';
    g[12][156] = 'C';

    g
}

pub fn build_level_1_3() -> Vec<Vec<char>> {
    let cols = LEVEL_COLS as usize;
    let rows = LEVEL_ROWS as usize;
    let mut g: Vec<Vec<char>> = (0..rows).map(|_| vec![' '; cols]).collect();

    for c in 0..12 {
        g[13][c] = 'G';
    }
    for c in 138..cols {
        g[13][c] = 'G';
    }

    g[12][1] = 'M';

    // 普通走跳可以跨过每一段，升降台两端也各留一块宽落脚点。
    for (start, end, row) in [
        (14, 19, 10),
        (22, 25, 8),
        (28, 31, 7),
        (39, 44, 7),
        (47, 52, 9),
        (56, 61, 8),
        (64, 68, 7),
        (76, 81, 7),
        (85, 90, 9),
        (93, 97, 8),
        (101, 105, 7),
        (113, 117, 7),
        (121, 126, 8),
        (129, 134, 10),
    ] {
        g[row][start..=end].fill('S');
    }
    for col in [35, 72, 109] {
        g[7][col] = 'L';
    }
    for (col, row) in [(42, 6), (59, 7), (88, 8), (124, 7), (148, 12)] {
        g[row][col] = 'r';
    }
    g[9][6] = 'U';
    g[9][17] = 'f';
    g[7][95] = 'f';
    for (row, start) in [(7, 22), (6, 28), (6, 64), (6, 77), (6, 113), (9, 130)] {
        g[row][start..start + 3].fill('o');
    }
    g[9][144] = '*';

    g[7][156] = 'F';

    g
}

pub fn build_level_1_4() -> Vec<Vec<char>> {
    let cols = LEVEL_COLS as usize;
    let rows = LEVEL_ROWS as usize;
    let mut g: Vec<Vec<char>> = (0..rows).map(|_| vec![' '; cols]).collect();

    for c in 0..cols {
        g[13][c] = 'D';
    }

    for &(start, end) in [(35usize, 39usize), (70, 75), (110, 115)].iter() {
        for c in start..=end {
            g[13][c] = 'l';
            g[12][c] = 'l';
        }
        let middle = (start + end) / 2;
        g[11][middle..=middle + 1].fill('S');
    }

    g[12][1] = 'M';

    for c in 28..32 {
        g[10][c] = 'D';
    }
    g[9][44..48].fill('D');
    for c in 60..64 {
        g[10][c] = 'D';
    }
    for c in 80..84 {
        g[10][c] = 'D';
    }
    g[9][92..98].fill('D');

    for c in 0..30 {
        g[2][c] = 'D';
    }
    for c in 100..145 {
        g[2][c] = 'D';
    }

    g[11][12] = 'f';
    g[11][120] = 'f';
    g[9][28..32].fill('o');
    g[8][44..48].fill('o');
    g[9][60..64].fill('o');
    g[9][80..84].fill('o');
    g[8][92..98].fill('o');
    g[12][20] = 'g';
    g[12][55] = 'k';
    g[12][88] = 'g';
    g[12][125] = 'k';

    g[12][140] = 'b';

    g[12][156] = 'A';

    g
}
