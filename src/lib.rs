//! Repro: three deliberately-parallel `#[test]` functions (one named
//! test per scenario) with identical bodies, each marked as intended
//! with `// qual:allow(dry, duplicate)`.

pub fn step(x: u32, y: u32) -> u32 {
    x.wrapping_add(y).wrapping_mul(3)
}

#[cfg(test)]
mod tests {
    use super::*;

    // qual:allow(dry, duplicate) reason: "one named test per scenario, parallel by design"
    #[test]
    fn scenario_alpha() {
        let a = step(1, 2);
        let b = step(a, 3);
        let c = step(b, 4);
        let d = step(c, 5);
        let e = step(d, 6);
        let f = step(e, 7);
        assert!(f > 0);
        assert_ne!(f, 1);
    }

    // qual:allow(dry, duplicate) reason: "one named test per scenario, parallel by design"
    #[test]
    fn scenario_beta() {
        let a = step(1, 2);
        let b = step(a, 3);
        let c = step(b, 4);
        let d = step(c, 5);
        let e = step(d, 6);
        let f = step(e, 7);
        assert!(f > 0);
        assert_ne!(f, 1);
    }

    // qual:allow(dry, duplicate) reason: "one named test per scenario, parallel by design"
    #[test]
    fn scenario_gamma() {
        let a = step(1, 2);
        let b = step(a, 3);
        let c = step(b, 4);
        let d = step(c, 5);
        let e = step(d, 6);
        let f = step(e, 7);
        assert!(f > 0);
        assert_ne!(f, 1);
    }
}
