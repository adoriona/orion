use std::rc::Rc;

use super::value::{Length, Value};
use crate::geometry::{Matrix, multiply};

const TRANSLATE: &str = "translate";
const SCALE: &str = "scale";
const ROTATE: &str = "rotate";
const FLAT: f32 = 1e-9;
const HALF_TURN: f32 = std::f32::consts::PI;
const FULL_TURN: f32 = std::f32::consts::TAU;

/// A length on each axis: pixels plus a share of the box.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Shift {
    pub px: [f32; 2],
    pub fraction: [f32; 2],
}

impl Shift {
    pub const CENTRE: Self = Self {
        px: [0.0, 0.0],
        fraction: [0.5, 0.5],
    };

    pub fn of(&self, size: [f32; 2]) -> [f32; 2] {
        [0, 1].map(|axis| self.px[axis] + self.fraction[axis] * size[axis])
    }

    pub(super) fn from_values(axes: &[Value], em: f32) -> Self {
        let mut out = Self::default();
        for (axis, value) in axes.iter().take(2).enumerate() {
            match value {
                Value::Length(Length::Percent(share)) => out.fraction[axis] = *share,
                value => out.px[axis] = value.px(em).unwrap_or_default(),
            }
        }
        out
    }
}

/// A matrix whose offset still depends on the size of the box: `px + share * size`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct SizedMatrix {
    linear: [f32; 4],
    px: [f32; 2],
    share: [f32; 4],
}

impl SizedMatrix {
    const IDENTITY: Self = Self {
        linear: Matrix::IDENTITY.linear,
        px: [0.0, 0.0],
        share: [0.0; 4],
    };

    fn after(&self, first: &Self) -> Self {
        let turned = multiply(self.linear, first.share);
        let place = Matrix {
            linear: self.linear,
            offset: self.px,
        };
        Self {
            linear: multiply(self.linear, first.linear),
            px: place.map(first.px),
            share: [0, 1, 2, 3].map(|i| self.share[i] + turned[i]),
        }
    }

    fn at(&self, size: [f32; 2]) -> Matrix {
        let share = Matrix {
            linear: self.share,
            offset: self.px,
        };
        Matrix {
            linear: self.linear,
            offset: share.map(size),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Step {
    Translate(Shift),
    Scale([f32; 2]),
    /// Radians, clockwise.
    Rotate(f32),
    /// What is left of two lists that do not match, half way between them.
    Matrix(SizedMatrix),
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn lerp_all<const N: usize>(a: [f32; N], b: [f32; N], t: f32) -> [f32; N] {
    std::array::from_fn(|i| lerp(a[i], b[i], t))
}

impl Step {
    fn from_value(value: &Value, em: f32) -> Option<Self> {
        let Value::Call(name, args) = value else {
            return None;
        };
        let number = |index: usize| args.get(index).and_then(|arg| arg.px(em));
        match name.as_str() {
            TRANSLATE => Some(Step::Translate(Shift::from_values(args, em))),
            SCALE => Some(Step::Scale([number(0)?, number(1)?])),
            ROTATE => Some(Step::Rotate(number(0)?.to_radians())),
            _ => None,
        }
    }

    fn matrix(&self) -> SizedMatrix {
        let identity = SizedMatrix::IDENTITY;
        match *self {
            Step::Translate(shift) => SizedMatrix {
                px: shift.px,
                share: [shift.fraction[0], 0.0, 0.0, shift.fraction[1]],
                ..identity
            },
            Step::Scale([x, y]) => SizedMatrix {
                linear: [x, 0.0, 0.0, y],
                ..identity
            },
            Step::Rotate(angle) => SizedMatrix {
                linear: rotation(angle),
                ..identity
            },
            Step::Matrix(matrix) => matrix,
        }
    }

    /// The step of the same kind that does nothing.
    fn neutral(&self) -> Self {
        match self {
            Step::Translate(_) => Step::Translate(Shift::default()),
            Step::Scale(_) => Step::Scale([1.0, 1.0]),
            Step::Rotate(_) => Step::Rotate(0.0),
            Step::Matrix(_) => Step::Matrix(SizedMatrix::IDENTITY),
        }
    }

    fn mix(&self, to: &Self, t: f32) -> Option<Self> {
        match (*self, *to) {
            (Step::Translate(a), Step::Translate(b)) => Some(Step::Translate(Shift {
                px: lerp_all(a.px, b.px, t),
                fraction: lerp_all(a.fraction, b.fraction, t),
            })),
            (Step::Scale(a), Step::Scale(b)) => Some(Step::Scale(lerp_all(a, b, t))),
            (Step::Rotate(a), Step::Rotate(b)) => Some(Step::Rotate(lerp(a, b, t))),
            _ => None,
        }
    }
}

fn rotation(angle: f32) -> [f32; 4] {
    let (sin, cos) = angle.sin_cos();
    [cos, sin, -sin, cos]
}

/// A matrix taken apart as CSS Transforms does to go from one to another.
struct Parts {
    scale: [f32; 2],
    angle: f32,
    rest: [f32; 4],
}

impl Parts {
    fn of(linear: [f32; 4]) -> Option<Self> {
        let [a, b, c, d] = linear;
        let determinant = a * d - b * c;
        if determinant.abs() < FLAT {
            return None;
        }
        let mut scale = [a.hypot(b), c.hypot(d)];
        if determinant < 0.0 {
            scale[usize::from(a >= d)] *= -1.0;
        }
        let rows = [a / scale[0], b / scale[0], c / scale[1], d / scale[1]];
        let angle = rows[1].atan2(rows[0]);
        Some(Self {
            scale,
            angle,
            rest: multiply(rotation(-angle), rows),
        })
    }

    fn mix(mut self, mut to: Self, t: f32) -> [f32; 4] {
        let flipped = |a: &Self, b: &Self| a.scale[0] < 0.0 && b.scale[1] < 0.0;
        if flipped(&self, &to) || flipped(&to, &self) {
            self.scale = self.scale.map(|side| -side);
            self.angle += if self.angle < 0.0 {
                HALF_TURN
            } else {
                -HALF_TURN
            };
        }
        if (self.angle - to.angle).abs() > HALF_TURN {
            if self.angle > to.angle {
                self.angle -= FULL_TURN;
            } else {
                to.angle -= FULL_TURN;
            }
        }
        let rest = lerp_all(self.rest, to.rest, t);
        let turned = multiply(rotation(lerp(self.angle, to.angle, t)), rest);
        let [x, y] = lerp_all(self.scale, to.scale, t);
        [turned[0] * x, turned[1] * x, turned[2] * y, turned[3] * y]
    }
}

fn product(steps: impl Iterator<Item = Step>) -> SizedMatrix {
    steps.fold(SizedMatrix::IDENTITY, |all, step| all.after(&step.matrix()))
}

/// Lists that do not match meet as matrices; one that flattens the box jumps half way.
fn mix_matrices(a: SizedMatrix, b: SizedMatrix, t: f32) -> SizedMatrix {
    let linear = match (Parts::of(a.linear), Parts::of(b.linear)) {
        (Some(from), Some(to)) => from.mix(to, t),
        _ => return if t < 0.5 { a } else { b },
    };
    SizedMatrix {
        linear,
        px: lerp_all(a.px, b.px, t),
        share: lerp_all(a.share, b.share, t),
    }
}

/// The value of `transform`; empty for `none`.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Transform(Option<Rc<[Step]>>);

impl Transform {
    pub(super) fn from_value(value: &Value, em: f32) -> Self {
        let steps = value.items().iter();
        let steps: Vec<Step> = steps.filter_map(|v| Step::from_value(v, em)).collect();
        Self::from_steps(steps)
    }

    fn from_steps(steps: Vec<Step>) -> Self {
        let still = steps.iter().all(|step| *step == step.neutral());
        Self((!still).then(|| steps.into()))
    }

    fn steps(&self) -> &[Step] {
        self.0.as_deref().unwrap_or_default()
    }

    pub fn is_none(&self) -> bool {
        self.0.is_none()
    }

    /// In the coordinates of the box, from its top left corner.
    pub fn matrix(&self, size: [f32; 2], origin: Shift) -> Option<Matrix> {
        let steps = self.0.as_deref()?;
        if let [Step::Translate(shift)] = steps {
            return Some(Matrix {
                offset: shift.of(size),
                ..Matrix::IDENTITY
            });
        }
        let matrix = product(steps.iter().copied()).at(size);
        let origin = origin.of(size);
        let back = Matrix {
            offset: origin.map(|v| -v),
            ..Matrix::IDENTITY
        };
        let mut matrix = matrix.after(&back);
        matrix.offset = [0, 1].map(|axis| matrix.offset[axis] + origin[axis]);
        Some(matrix)
    }

    pub fn mix(&self, to: &Self, t: f32) -> Self {
        let (a, b) = (self.steps(), to.steps());
        let from = |i: usize| a.get(i).copied().unwrap_or_else(|| b[i].neutral());
        let into = |i: usize| b.get(i).copied().unwrap_or_else(|| a[i].neutral());
        let count = a.len().max(b.len());
        let mut steps = Vec::with_capacity(count);
        for i in 0..count {
            if let Some(step) = from(i).mix(&into(i), t) {
                steps.push(step);
                continue;
            }
            let rest = mix_matrices(
                product((i..count).map(from)),
                product((i..count).map(into)),
                t,
            );
            steps.push(Step::Matrix(rest));
            break;
        }
        Self::from_steps(steps)
    }
}
