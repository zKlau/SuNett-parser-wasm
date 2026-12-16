// GPIF bend effect builders
use crate::io::gpif::model::WhammyInfo;
use crate::model::effects::{BendEffect, BendPoint, BEND_EFFECT_MAX_POSITION, GP_BEND_SEMITONE};
use crate::model::enums::BendType;

/// Build bend effect from GPIF origin/middle/destination values (float, in 1/100 semitone).
pub(crate) fn build_bend_effect_full(
    origin: f64,
    middle: Option<f64>,
    destination: f64,
    origin_offset: Option<f64>,
    middle_offset1: Option<f64>,
    middle_offset2: Option<f64>,
    destination_offset: Option<f64>,
) -> BendEffect {
    let mut bend = BendEffect::default();
    let origin_val = to_point_value(origin);
    let dest_val = to_point_value(destination);
    let peak = middle.unwrap_or(0.0).max(origin).max(destination);

    if peak > origin && peak > destination {
        bend.kind = BendType::BendRelease;
    } else if origin == 0.0 && destination > 0.0 {
        bend.kind = BendType::Bend;
    } else if origin > 0.0 && destination == 0.0 {
        bend.kind = BendType::ReleaseUp;
    } else if origin > 0.0 && destination > 0.0 {
        if destination > origin {
            bend.kind = BendType::Bend;
        } else if destination < origin {
            bend.kind = BendType::ReleaseUp;
        } else {
            bend.kind = BendType::Bend;
        }
    }

    bend.value = (peak / GP_BEND_SEMITONE as f64 * 2.0).round() as i16;

    // Compute positions (0-12 range). GPIF offsets are percentages (0-100).
    let p0 = origin_offset
        .map(to_point_position)
        .unwrap_or(0);
    let p2 = destination_offset
        .map(to_point_position)
        .unwrap_or(BEND_EFFECT_MAX_POSITION);

    let mid_val = middle
        .map(to_point_value)
        .unwrap_or(((origin_val as i16 + dest_val as i16) / 2) as i8);
    let p1 = middle_offset1
        .map(to_point_position)
        .unwrap_or(BEND_EFFECT_MAX_POSITION / 2);
    let hold_end = middle_offset2
        .map(to_point_position)
        .filter(|&position| middle.is_some() && position > p1 && position <= p2);

    bend.points.push(bend_point(p0, origin_val));
    bend.points.push(bend_point(p1, mid_val));
    if let Some(position) = hold_end {
        bend.points.push(bend_point(position, mid_val));
    }
    bend.points.push(bend_point(p2, dest_val));
    bend
}

fn to_point_value(value: f64) -> i8 {
    (value / GP_BEND_SEMITONE as f64).round() as i8
}

fn to_point_position(offset: f64) -> u8 {
    (offset / 100.0 * BEND_EFFECT_MAX_POSITION as f64).round() as u8
}

fn bend_point(position: u8, value: i8) -> BendPoint {
    BendPoint {
        position,
        value,
        vibrato: false,
    }
}

/// Build bend effect from simple origin/destination values (backwards compatible).
pub(crate) fn build_bend_effect(origin: f64, destination: f64) -> BendEffect {
    build_bend_effect_full(origin, None, destination, None, None, None, None)
}

/// Build a whammy bar bend effect from GPIF Whammy element attributes.
pub(crate) fn build_whammy_effect(w: &WhammyInfo) -> BendEffect {
    let mut whammy = build_bend_effect_full(
        w.origin_value.unwrap_or(0.0),
        w.middle_value,
        w.destination_value.unwrap_or(0.0),
        w.origin_offset,
        w.middle_offset1,
        w.middle_offset2,
        w.destination_offset,
    );
    if whammy.kind == BendType::BendRelease {
        whammy.kind = BendType::InvertedDip;
    }
    whammy
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(bend: &BendEffect) -> Vec<(u8, i8)> {
        bend.points.iter().map(|p| (p.position, p.value)).collect()
    }

    #[test]
    fn bend_released_to_zero_keeps_its_peak_and_hold() {
        let bend = build_bend_effect_full(
            0.0,
            Some(100.0),
            0.0,
            Some(0.0),
            Some(25.0),
            Some(50.0),
            Some(100.0),
        );
        assert_eq!(bend.kind, BendType::BendRelease);
        assert_eq!(bend.value, 8);
        assert_eq!(points(&bend), vec![(0, 0), (3, 4), (6, 4), (12, 0)]);
    }

    #[test]
    fn partial_release_is_a_bend_release() {
        let bend =
            build_bend_effect_full(0.0, Some(125.0), 75.0, None, Some(50.0), Some(50.0), None);
        assert_eq!(bend.kind, BendType::BendRelease);
        assert_eq!(bend.value, 10);
        assert_eq!(points(&bend), vec![(0, 0), (6, 5), (12, 3)]);
    }

    #[test]
    fn plain_bend_and_release_are_unchanged() {
        let up = build_bend_effect_full(0.0, Some(50.0), 100.0, None, Some(50.0), Some(50.0), None);
        assert_eq!(up.kind, BendType::Bend);
        assert_eq!(points(&up), vec![(0, 0), (6, 2), (12, 4)]);
        let down =
            build_bend_effect_full(100.0, Some(50.0), 0.0, None, Some(50.0), Some(50.0), None);
        assert_eq!(down.kind, BendType::ReleaseUp);
        assert_eq!(points(&down), vec![(0, 4), (6, 2), (12, 0)]);
    }

    #[test]
    fn hold_past_the_end_of_the_bend_is_ignored() {
        let bend = build_bend_effect_full(
            0.0,
            Some(100.0),
            100.0,
            None,
            Some(50.0),
            Some(100.0),
            Some(50.0),
        );
        assert_eq!(points(&bend), vec![(0, 0), (6, 4), (6, 4)]);
    }
}
