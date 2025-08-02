use crate::{SingleMeasurement, Vec3};

#[derive(Debug, PartialEq)]
pub enum TrilaterationSolution {
    None,
    One(Vec3),
    Two(Vec3, Vec3),
}

/// Calculates the intersection of all three measurements. Returns two values if there an intersection, None if there no intersection.
/// The formula is based on https://stackoverflow.com/questions/1406375/finding-intersection-points-between-3-spheres
/// because I'm to lazy to think in 3 dimensions for myself.
/// I've only changed the order of w to be calculated later to only calculate it when needed
pub fn trilaterate(
    a: SingleMeasurement,
    b: SingleMeasurement,
    c: SingleMeasurement,
) -> TrilaterationSolution {
    let p21 = b.position - a.position;
    let p31 = c.position - a.position;
    let d = p21.norm();

    let u = p21 / d;
    let i = u * p31;
    let v = p31 - (u * i);
    let v = v / v.norm();
    let j = v * p31;

    let x = 0.5 / d * (a.distance.powi(2) - b.distance.powi(2) + d.powi(2));
    let y =
        0.5 / j * (a.distance.powi(2) - c.distance.powi(2) - (2. * i * x) + i.powi(2) + j.powi(2));

    let radicand = a.distance.powi(2) - x.powi(2) - y.powi(2);
    if radicand <= f64::EPSILON {
        return TrilaterationSolution::None;
    }

    let sxy = a.position + (u * x) + (v * y);
    let z = radicand.sqrt();
    let w = u.cross_product(v);
    let sz = w * z;
    let solution_1 = sxy + sz;
    let solution_2 = sxy - sz;

    if solution_1.distance(solution_2) <= 1.0 {
        let solution = (solution_1 + solution_2) / 2.;
        TrilaterationSolution::One(solution)
    } else {
        TrilaterationSolution::Two(solution_1, solution_2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_two_solutions() {
        let a = SingleMeasurement {
            distance: 6.,
            position: Vec3 {
                x: 0.,
                y: 0.,
                z: 0.,
            },
        };
        let b = SingleMeasurement {
            distance: 5.,
            position: Vec3 {
                x: 10.,
                y: 0.,
                z: 0.,
            },
        };
        let c = SingleMeasurement {
            distance: 3.,
            position: Vec3 {
                x: 6.,
                y: 3.,
                z: 0.,
            },
        };
        let result = trilaterate(a, b, c);

        assert_eq!(
            result,
            TrilaterationSolution::Two(
                Vec3 {
                    x: 5.550000000000001,
                    y: 0.8999999999999986,
                    z: 2.0946360065653398
                },
                Vec3 {
                    x: 5.550000000000001,
                    y: 0.8999999999999986,
                    z: -2.0946360065653398
                }
            )
        )
    }

    #[test]
    fn test_no_solution() {
        let a = SingleMeasurement {
            distance: 6.,
            position: Vec3 {
                x: 0.,
                y: 0.,
                z: 0.,
            },
        };
        let b = SingleMeasurement {
            distance: 5.,
            position: Vec3 {
                x: 10.,
                y: 0.,
                z: 50.,
            },
        };
        let c = SingleMeasurement {
            distance: 3.,
            position: Vec3 {
                x: 6.,
                y: 3.,
                z: 0.,
            },
        };
        let result = trilaterate(a, b, c);

        assert_eq!(result, TrilaterationSolution::None)
    }
}
