// Pure simulation in cm/s. This code does not drive any motor pins.
#[derive(Default)]
struct Controller {
    armed: bool,
}
impl Controller {
    fn sample(
        &mut self,
        l: f64,
        r: f64,
        age_ms: u32,
        obstacle: bool,
        arm_event: bool,
    ) -> (f64, f64) {
        let valid = (0.0..=1.0).contains(&l)
            && (0.0..=1.0).contains(&r)
            && (0.25..1.8).contains(&(l + r))
            && age_ms <= 60
            && !obstacle;
        self.armed = valid && (self.armed || arm_event);
        if !self.armed {
            return (0., 0.);
        }
        let turn = 5. * (l - r);
        (9. - turn, 9. + turn)
    }
}
#[test]
fn track_and_stop() {
    let mut c = Controller::default();
    assert_eq!(c.sample(0.8, 0.2, 0, false, false), (0., 0.));
    let (l, r) = c.sample(0.8, 0.2, 0, false, true);
    assert_eq!((l, r), (6., 12.));
    assert_eq!((l + r) / 2. / ((r - l) / 12.), 18.);
    for (a, b, age, obs) in [
        (0., 0., 0, false),
        (1., 1., 0, false),
        (0.5, 0.5, 61, false),
        (0.5, 0.5, 0, true),
    ] {
        assert_eq!(c.sample(a, b, age, obs, false), (0., 0.));
        assert_eq!(c.sample(0.6, 0.4, 0, false, false), (0., 0.));
        assert_ne!(c.sample(0.6, 0.4, 0, false, true), (0., 0.));
    }
}
