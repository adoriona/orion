const IDENTITY: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
const SAME: f32 = 1e-5;
const FLAT: f32 = 1e-9;

pub(crate) fn intersect(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    let x0 = a[0].max(b[0]);
    let y0 = a[1].max(b[1]);
    let x1 = (a[0] + a[2]).min(b[0] + b[2]);
    let y1 = (a[1] + a[3]).min(b[1] + b[3]);
    [x0, y0, (x1 - x0).max(0.0), (y1 - y0).max(0.0)]
}

pub(crate) fn overlap(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] < b[0] + b[2] && a[1] < b[1] + b[3] && a[0] + a[2] > b[0] && a[1] + a[3] > b[1]
}

pub(crate) fn contains(rect: [f32; 4], [x, y]: [f32; 2]) -> bool {
    x >= rect[0] && y >= rect[1] && x < rect[0] + rect[2] && y < rect[1] + rect[3]
}

/// Product of two 2x2 matrices stored by columns, as in the CSS `matrix()`.
pub(crate) fn multiply(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        a[0] * b[0] + a[2] * b[1],
        a[1] * b[0] + a[3] * b[1],
        a[0] * b[2] + a[2] * b[3],
        a[1] * b[2] + a[3] * b[3],
    ]
}

/// A change of place, size and angle: `linear` is `a, b, c, d` of the CSS `matrix()` and `offset`
/// its `e, f`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Matrix {
    pub linear: [f32; 4],
    pub offset: [f32; 2],
}

impl Matrix {
    pub const IDENTITY: Self = Self {
        linear: IDENTITY,
        offset: [0.0, 0.0],
    };

    pub fn map(&self, point: [f32; 2]) -> [f32; 2] {
        let [x, y] = self.turn(point);
        [x + self.offset[0], y + self.offset[1]]
    }

    fn turn(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        let [a, b, c, d] = self.linear;
        [a * x + c * y, b * x + d * y]
    }

    /// The matrix that does `first` and then this one.
    pub(crate) fn after(&self, first: &Matrix) -> Matrix {
        Matrix {
            linear: multiply(self.linear, first.linear),
            offset: self.map(first.offset),
        }
    }

    pub(crate) fn determinant(&self) -> f32 {
        let [a, b, c, d] = self.linear;
        a * d - b * c
    }

    pub(crate) fn is_straight(&self) -> bool {
        let pairs = self.linear.iter().zip(IDENTITY);
        pairs.into_iter().all(|(a, b)| (a - b).abs() < SAME)
    }

    pub(crate) fn inverse(&self) -> Option<Matrix> {
        let determinant = self.determinant();
        if determinant.abs() < FLAT {
            return None;
        }
        let [a, b, c, d] = self.linear;
        let mut inverse = Matrix {
            linear: [d, -b, -c, a].map(|v| v / determinant),
            offset: [0.0, 0.0],
        };
        inverse.offset = inverse.turn(self.offset).map(|v| -v);
        Some(inverse)
    }

    /// The upright box around a rect once it is in its new place.
    pub(crate) fn bounds(&self, [x, y, width, height]: [f32; 4]) -> [f32; 4] {
        let corners = [
            [x, y],
            [x + width, y],
            [x, y + height],
            [x + width, y + height],
        ]
        .map(|corner| self.map(corner));
        let edge = |axis: usize, pick: fn(f32, f32) -> f32| {
            let along = corners.map(|corner| corner[axis]);
            along.into_iter().reduce(pick).unwrap_or_default()
        };
        let [left, top] = [0, 1].map(|axis| edge(axis, f32::min));
        [left, top, edge(0, f32::max) - left, edge(1, f32::max) - top]
    }
}
