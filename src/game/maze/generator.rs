//! 迷宫生成：从随机边界向外扩展，保留岔路和支路尽头。
//!
//! 坐标有两套，别混：
//! - **格坐标**（cell）：迷宫的房间，`cells_w × cells_h`。
//! - **瓦片坐标**（tile）：真正画出来的网格，`(2·cells_w+1) × (2·cells_h+1)`，
//!   奇数行列是房间，偶数行列是墙或被挖开的通道。

use rand::Rng;

/// 瓦片网格的边长。
pub const fn tile_dims(cells_w: usize, cells_h: usize) -> (usize, usize) {
    (cells_w * 2 + 1, cells_h * 2 + 1)
}

/// 房间 (cx, cy) 对应的瓦片坐标。
pub const fn cell_to_tile(cx: usize, cy: usize) -> (usize, usize) {
    (cx * 2 + 1, cy * 2 + 1)
}

/// 生成一张完美迷宫，返回 `walls[row * w + col]`（`true` = 墙）。
pub fn generate<R: Rng + ?Sized>(cells_w: usize, cells_h: usize, rng: &mut R) -> Vec<bool> {
    let cells_w = cells_w.max(1);
    let cells_h = cells_h.max(1);
    let (w, h) = tile_dims(cells_w, cells_h);
    let mut walls = vec![true; w * h];
    let mut frontier = vec![(0, 0, 0, 0)];
    while !frontier.is_empty() {
        let i = rng.gen_range(0..frontier.len());
        let (from_x, from_y, x, y) = frontier.swap_remove(i);
        let (tx, ty) = cell_to_tile(x, y);
        if !walls[ty * w + tx] {
            continue;
        }
        walls[ty * w + tx] = false;
        let (fx, fy) = cell_to_tile(from_x, from_y);
        walls[((fy + ty) / 2) * w + (fx + tx) / 2] = false;

        // 随机 Prim 树。外围预留四个尽头，确保出口、钥匙和两个开关各有支路。
        if cells_w >= 6
            && cells_h >= 4
            && ((x == cells_w - 1 && y == 0)
                || (y == cells_h - 1 && [0, cells_w / 2, cells_w - 1].contains(&x)))
        {
            continue;
        }
        for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let (Some(nx), Some(ny)) = (x.checked_add_signed(dx), y.checked_add_signed(dy)) else {
                continue;
            };
            if nx < cells_w && ny < cells_h && walls[(2 * ny + 1) * w + 2 * nx + 1] {
                frontier.push((x, y, nx, ny));
            }
        }
    }
    walls
}

/// 从 `start` 出发到每个可通行瓦片的步数；走不到的是 `None`。
pub fn distances(walls: &[bool], w: usize, h: usize, start: (usize, usize)) -> Vec<Option<u32>> {
    let mut dist = vec![None; w * h];
    if walls[start.1 * w + start.0] {
        return dist;
    }
    let mut queue = std::collections::VecDeque::from([start]);
    dist[start.1 * w + start.0] = Some(0);
    while let Some((x, y)) = queue.pop_front() {
        let step = dist[y * w + x].unwrap_or(0);
        for (dx, dy) in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)] {
            let nx = x as isize + dx;
            let ny = y as isize + dy;
            if nx < 0 || ny < 0 || nx >= w as isize || ny >= h as isize {
                continue;
            }
            let (nx, ny) = (nx as usize, ny as usize);
            if walls[ny * w + nx] || dist[ny * w + nx].is_some() {
                continue;
            }
            dist[ny * w + nx] = Some(step + 1);
            queue.push_back((nx, ny));
        }
    }
    dist
}

fn dead_ends(walls: &[bool], w: usize) -> impl Iterator<Item = usize> + '_ {
    (0..walls.len()).filter(move |&i| {
        !walls[i]
            && [i - 1, i + 1, i - w, i + w]
                .iter()
                .filter(|&&j| !walls[j])
                .count()
                == 1
    })
}

/// 最大化绕行距离，避免钥匙出现在直达出口的路上。
pub fn pick_key_tile(
    walls: &[bool],
    w: usize,
    h: usize,
    start: (usize, usize),
    exit: (usize, usize),
) -> Option<(usize, usize)> {
    let from_start = distances(walls, w, h, start);
    let from_exit = distances(walls, w, h, exit);
    dead_ends(walls, w)
        .filter(|&i| (i % w, i / w) != start && (i % w, i / w) != exit)
        .max_by_key(|&i| {
            let a = from_start[i].unwrap_or(0);
            let b = from_exit[i].unwrap_or(0);
            (a + b, a.min(b))
        })
        .map(|i| (i % w, i / w))
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Switch {
    pub pad: (i32, i32),
    pub barrier: (i32, i32),
}

/// 门只封住目标所在支路的最后一格。开关各在独立的尽头，换色不会把玩家关住。
pub(super) fn switches(
    walls: &[bool],
    w: usize,
    level: u8,
    key: Option<(usize, usize)>,
    exit: (usize, usize),
    rng: &mut impl Rng,
) -> Vec<Switch> {
    let Some(key) = key else { return Vec::new() };
    let count = match level {
        1..=4 => 0,
        5..=6 => 1,
        _ => 2,
    };
    let mut result = Vec::new();
    let point = |i: usize| ((i % w) as i32, (i / w) as i32);
    for (target, from) in [(key, (1, 1)), (exit, key)].into_iter().take(count) {
        let distance = distances(walls, w, walls.len() / w, from);
        let i = target.1 * w + target.0;
        let barrier = [i - 1, i + 1, i - w, i + w]
            .into_iter()
            .find(|&j| !walls[j])
            .expect("目标房间有入口");
        let pad = dead_ends(walls, w)
            .filter(|&j| ![(1, 1), key, exit].contains(&(j % w, j / w)))
            .filter(|&j| !result.iter().any(|s: &Switch| s.pad == point(j)))
            .min_by_key(|&j| distance[j].unwrap_or_default().abs_diff(8))
            .expect("已预留开关支路");
        result.push(Switch {
            pad: point(pad),
            barrier: point(barrier),
        });
    }
    // 熟悉双门后，观察钥匙旁的图案才能判断先开哪扇门。
    if level >= 8 && rng.gen_bool(0.5) {
        result.reverse();
    }
    result
}
