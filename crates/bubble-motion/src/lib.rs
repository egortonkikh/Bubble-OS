//! Пружинная физика для анимаций Bubble OS.
//!
//! Модель — демпфированный гармонический осциллятор с единичной массой:
//!
//! ```text
//! x'' + 2 * ζ * ω * x' + ω² * x = 0,   где x = value - target
//! ```
//!
//! * `response` — время отклика в секундах: чем меньше, тем быстрее пружина
//!   приходит к цели (период собственных колебаний `2π / ω`).
//! * `damping_ratio` — доля демпфирования: `1.0` — критическое (без перелёта),
//!   меньше `1.0` — с перелётом, больше `1.0` — вязкое.
//!
//! Решение на каждом шаге вычисляется аналитически, поэтому результат не
//! зависит от частоты кадров, а шаг с любым `dt` остаётся устойчивым.

use std::time::Duration;

/// Порог по расстоянию до цели (в единицах анимируемой величины), ниже
/// которого пружина считается остановившейся.
pub const DEFAULT_DISPLACEMENT_EPSILON: f64 = 0.001;

/// Порог по скорости (единиц в секунду), ниже которого пружина считается
/// остановившейся.
pub const DEFAULT_VELOCITY_EPSILON: f64 = 0.01;

/// Параметры пружины.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringSpec {
    response: f64,
    damping_ratio: f64,
}

impl SpringSpec {
    /// Создаёт параметры пружины.
    ///
    /// # Panics
    ///
    /// Паникует, если `response` не является конечным положительным числом
    /// или `damping_ratio` не является конечным неотрицательным числом.
    #[must_use]
    pub fn new(response: f64, damping_ratio: f64) -> Self {
        assert!(
            response.is_finite() && response > 0.0,
            "response должен быть конечным положительным числом, получено {response}"
        );
        assert!(
            damping_ratio.is_finite() && damping_ratio >= 0.0,
            "damping_ratio должен быть конечным неотрицательным числом, получено {damping_ratio}"
        );

        Self {
            response,
            damping_ratio,
        }
    }

    /// Время отклика в секундах.
    #[must_use]
    pub fn response(self) -> f64 {
        self.response
    }

    /// Доля демпфирования.
    #[must_use]
    pub fn damping_ratio(self) -> f64 {
        self.damping_ratio
    }

    /// Собственная угловая частота `ω = 2π / response`, рад/с.
    #[must_use]
    pub fn angular_frequency(self) -> f64 {
        std::f64::consts::TAU / self.response
    }

    /// Жёсткость пружины `k = ω²` при единичной массе.
    #[must_use]
    pub fn stiffness(self) -> f64 {
        let omega = self.angular_frequency();
        omega * omega
    }

    /// Коэффициент демпфирования `c = 2 * ζ * ω`.
    #[must_use]
    pub fn damping(self) -> f64 {
        2.0 * self.damping_ratio * self.angular_frequency()
    }
}

/// Текущее состояние одной пружины: значение, скорость и цель.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringValue {
    value: f64,
    velocity: f64,
    target: f64,
    spec: SpringSpec,
}

impl SpringValue {
    /// Создаёт пружину в точке `value` с нулевой скоростью и целью `value`.
    #[must_use]
    pub fn new(value: f64, spec: SpringSpec) -> Self {
        Self {
            value,
            velocity: 0.0,
            target: value,
            spec,
        }
    }

    /// Текущее значение.
    #[must_use]
    pub fn value(&self) -> f64 {
        self.value
    }

    /// Текущая скорость (единиц в секунду).
    #[must_use]
    pub fn velocity(&self) -> f64 {
        self.velocity
    }

    /// Цель, к которой движется пружина.
    #[must_use]
    pub fn target(&self) -> f64 {
        self.target
    }

    /// Параметры пружины.
    #[must_use]
    pub fn spec(&self) -> SpringSpec {
        self.spec
    }

    /// Меняет цель, сохраняя текущую скорость.
    ///
    /// Именно это делает анимации прерываемыми: если цель сменилась на лету,
    /// движение продолжается с накопленной скоростью, без рывка.
    pub fn set_target(&mut self, target: f64) {
        if target.is_finite() {
            self.target = target;
        }
    }

    /// Меняет параметры пружины, сохраняя значение, скорость и цель.
    pub fn set_spec(&mut self, spec: SpringSpec) {
        self.spec = spec;
    }

    /// Мгновенно перемещает пружину в `value` и останавливает её.
    pub fn snap_to(&mut self, value: f64) {
        if value.is_finite() {
            self.value = value;
            self.target = value;
            self.velocity = 0.0;
        }
    }

    /// Продвигает пружину на `dt` секунд и возвращает новое значение.
    ///
    /// Неположительный или неконечный `dt` игнорируется. По достижении порога
    /// остановки значение точно приравнивается к цели.
    pub fn step(&mut self, dt: f64) -> f64 {
        if dt.is_finite() && dt > 0.0 {
            let (value, velocity) = advance(self.value, self.velocity, self.target, self.spec, dt);
            self.value = value;
            self.velocity = velocity;

            if self.is_settled() {
                self.value = self.target;
                self.velocity = 0.0;
            }
        }

        self.value
    }

    /// Продвигает пружину на `dt` и возвращает новое значение.
    pub fn step_duration(&mut self, dt: Duration) -> f64 {
        self.step(dt.as_secs_f64())
    }

    /// Остановилась ли пружина (с порогами по умолчанию).
    #[must_use]
    pub fn is_settled(&self) -> bool {
        self.is_settled_with(DEFAULT_DISPLACEMENT_EPSILON, DEFAULT_VELOCITY_EPSILON)
    }

    /// Остановилась ли пружина с заданными порогами.
    #[must_use]
    pub fn is_settled_with(&self, displacement_epsilon: f64, velocity_epsilon: f64) -> bool {
        (self.target - self.value).abs() <= displacement_epsilon
            && self.velocity.abs() <= velocity_epsilon
    }
}

/// Аналитическое решение уравнения пружины на отрезке `dt`.
fn advance(value: f64, velocity: f64, target: f64, spec: SpringSpec, dt: f64) -> (f64, f64) {
    let x0 = value - target;
    let v0 = velocity;
    let omega = spec.angular_frequency();
    let zeta = spec.damping_ratio;

    // В окрестности ζ = 1 критические формулы численно устойчивее.
    const CRITICAL_BAND: f64 = 1.0e-4;

    if (zeta - 1.0).abs() < CRITICAL_BAND {
        // Критическое демпфирование:
        // x(t) = (x0 + (v0 + ω x0) t) e^(-ω t)
        let b = v0 + omega * x0;
        let decay = (-omega * dt).exp();
        let x = (x0 + b * dt) * decay;
        let v = (v0 - omega * b * dt) * decay;
        (target + x, v)
    } else if zeta < 1.0 {
        // Недостаточное демпфирование (колебания с затуханием):
        // x(t) = e^(-ζωt) (c1 cos(ωd t) + c2 sin(ωd t))
        let omega_d = omega * (1.0 - zeta * zeta).sqrt();
        let decay = (-zeta * omega * dt).exp();
        let cos = (omega_d * dt).cos();
        let sin = (omega_d * dt).sin();

        let c1 = x0;
        let c2 = (v0 + zeta * omega * x0) / omega_d;

        let x = decay * (c1 * cos + c2 * sin);
        let v = decay * ((v0 * cos) - (zeta * omega * c2 + omega_d * c1) * sin);
        (target + x, v)
    } else {
        // Избыточное демпфирование:
        // x(t) = c1 e^(r1 t) + c2 e^(r2 t)
        let root = (zeta * zeta - 1.0).sqrt();
        let r1 = -omega * (zeta - root);
        let r2 = -omega * (zeta + root);

        let c1 = (v0 - r2 * x0) / (r1 - r2);
        let c2 = x0 - c1;

        let e1 = (r1 * dt).exp();
        let e2 = (r2 * dt).exp();

        let x = c1 * e1 + c2 * e2;
        let v = r1 * c1 * e1 + r2 * c2 * e2;
        (target + x, v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_to_settle(spring: &mut SpringValue, dt: f64, max_steps: usize) -> usize {
        let mut steps = 0;
        while !spring.is_settled() && steps < max_steps {
            spring.step(dt);
            steps += 1;
        }
        steps
    }

    #[test]
    fn spec_computes_frequency_and_damping() {
        let spec = SpringSpec::new(0.5, 1.0);
        let omega = std::f64::consts::TAU / 0.5;

        assert!((spec.angular_frequency() - omega).abs() < 1e-12);
        assert!((spec.stiffness() - omega * omega).abs() < 1e-12);
        assert!((spec.damping() - 2.0 * omega).abs() < 1e-12);
    }

    #[test]
    fn starts_at_rest_at_its_value() {
        let spec = SpringSpec::new(0.3, 1.0);
        let spring = SpringValue::new(42.0, spec);

        assert_eq!(spring.value(), 42.0);
        assert_eq!(spring.velocity(), 0.0);
        assert_eq!(spring.target(), 42.0);
        assert!(spring.is_settled());
    }

    #[test]
    fn critically_damped_approaches_without_overshoot() {
        let spec = SpringSpec::new(0.3, 1.0);
        let mut spring = SpringValue::new(0.0, spec);
        spring.set_target(100.0);

        let mut previous = 0.0;
        for _ in 0..600 {
            let value = spring.step(1.0 / 120.0);
            assert!(
                value >= previous - 1e-12,
                "значение пошло назад: {previous} -> {value}"
            );
            assert!(
                value <= 100.0 + 1e-9,
                "критическая пружина перелетела цель: {value}"
            );
            previous = value;
        }

        assert!(spring.is_settled());
        assert_eq!(spring.value(), 100.0);
        assert_eq!(spring.velocity(), 0.0);
    }

    #[test]
    fn underdamped_overshoots_and_then_settles() {
        let spec = SpringSpec::new(0.3, 0.5);
        let mut spring = SpringValue::new(0.0, spec);
        spring.set_target(1.0);

        let mut peak: f64 = 0.0;
        let mut steps = 0;
        while !spring.is_settled() && steps < 2_000 {
            peak = peak.max(spring.step(1.0 / 120.0));
            steps += 1;
        }

        assert!(peak > 1.05, "ожидался заметный перелёт, пик = {peak}");
        assert!(
            spring.is_settled(),
            "пружина не остановилась за {steps} шагов"
        );
        assert_eq!(spring.value(), 1.0);
    }

    #[test]
    fn overdamped_approaches_slowly_without_overshoot() {
        let spec = SpringSpec::new(0.3, 1.8);
        let mut spring = SpringValue::new(0.0, spec);
        spring.set_target(1.0);

        for _ in 0..600 {
            let value = spring.step(1.0 / 120.0);
            assert!(
                value <= 1.0 + 1e-9,
                "вязкая пружина перелетела цель: {value}"
            );
            assert!(value >= -1e-9);
        }

        assert!(run_to_settle(&mut spring, 1.0 / 120.0, 2_000) < 2_000);
        assert_eq!(spring.value(), 1.0);
    }

    #[test]
    fn result_is_independent_of_frame_rate() {
        let spec = SpringSpec::new(0.35, 0.8);

        let mut single = SpringValue::new(0.0, spec);
        single.set_target(1.0);
        single.step(0.25);

        let mut many = SpringValue::new(0.0, spec);
        many.set_target(1.0);
        for _ in 0..1_000 {
            many.step(0.25 / 1_000.0);
        }

        assert!(
            (single.value() - many.value()).abs() < 1e-9,
            "{} vs {}",
            single.value(),
            many.value()
        );
        assert!(
            (single.velocity() - many.velocity()).abs() < 1e-9,
            "{} vs {}",
            single.velocity(),
            many.velocity()
        );
    }

    #[test]
    fn retarget_keeps_velocity_for_interruptible_motion() {
        let spec = SpringSpec::new(0.3, 0.7);
        let mut spring = SpringValue::new(0.0, spec);
        spring.set_target(100.0);
        spring.step(0.05);

        let velocity_before = spring.velocity();
        assert!(velocity_before > 0.0, "пружина должна уже двигаться к цели");

        spring.set_target(0.0);

        assert_eq!(spring.target(), 0.0);
        assert_eq!(
            spring.velocity(),
            velocity_before,
            "скорость должна сохраниться при смене цели"
        );

        // И только следующий шаг меняет скорость.
        spring.step(0.01);
        assert!(spring.velocity() < velocity_before);
    }

    #[test]
    fn changing_spec_keeps_state() {
        let mut spring = SpringValue::new(0.0, SpringSpec::new(0.3, 0.7));
        spring.set_target(50.0);
        spring.step(0.05);

        let value = spring.value();
        let velocity = spring.velocity();
        let new_spec = SpringSpec::new(0.2, 1.0);
        spring.set_spec(new_spec);

        assert_eq!(spring.value(), value);
        assert_eq!(spring.velocity(), velocity);
        assert_eq!(spring.target(), 50.0);
        assert_eq!(spring.spec(), new_spec);
    }

    #[test]
    fn snap_to_stops_immediately() {
        let mut spring = SpringValue::new(0.0, SpringSpec::new(0.3, 0.7));
        spring.set_target(100.0);
        spring.step(0.02);

        spring.snap_to(7.0);

        assert_eq!(spring.value(), 7.0);
        assert_eq!(spring.target(), 7.0);
        assert_eq!(spring.velocity(), 0.0);
        assert!(spring.is_settled());
    }

    #[test]
    fn invalid_or_non_positive_dt_is_ignored() {
        let mut spring = SpringValue::new(0.0, SpringSpec::new(0.3, 1.0));
        spring.set_target(10.0);
        spring.step(0.05);

        let value = spring.value();
        let velocity = spring.velocity();

        for dt in [0.0, -0.1, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            spring.step(dt);
            assert_eq!(spring.value(), value);
            assert_eq!(spring.velocity(), velocity);
        }
    }

    #[test]
    fn step_duration_matches_step_seconds() {
        let spec = SpringSpec::new(0.4, 0.9);
        let mut by_duration = SpringValue::new(0.0, spec);
        let mut by_seconds = SpringValue::new(0.0, spec);
        by_duration.set_target(1.0);
        by_seconds.set_target(1.0);

        by_duration.step_duration(Duration::from_millis(50));
        by_seconds.step(0.05);

        assert_eq!(by_duration, by_seconds);
    }

    #[test]
    fn settled_thresholds_are_respected() {
        let spec = SpringSpec::new(0.3, 1.0);
        let mut spring = SpringValue::new(0.0, spec);
        spring.set_target(1.0);

        assert!(!spring.is_settled());

        // Один крошечный шаг: значение ещё далеко от цели.
        spring.step(1e-6);
        assert!(!spring.is_settled());

        run_to_settle(&mut spring, 1.0 / 60.0, 1_000);
        assert!(spring.is_settled());
        assert!(spring.is_settled_with(1e-9, 1e-9));
    }

    #[test]
    fn state_is_never_poisoned_by_invalid_values() {
        // set_target и snap_to игнорируют нечисловые значения — защита от
        // случайного NaN в размерах окна или координатах.
        let spec = SpringSpec::new(0.3, 1.0);
        let mut spring = SpringValue::new(0.0, spec);
        spring.set_target(f64::NAN);
        assert_eq!(spring.target(), 0.0);
        spring.snap_to(f64::INFINITY);
        assert_eq!(spring.value(), 0.0);
    }
}
