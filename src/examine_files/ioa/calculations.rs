use crate::data::Timeline;
use egui::Key;
use itertools::Itertools;

/// Divides the smaller value by the larger value. If both values are zero returns None to be handled by caller.
pub fn ratio_agreement(primary: f32, reli: f32) -> Option<f32> {
    if primary == 0.0 && reli == 0.0 {
        return None;
    }
    if primary >= reli {
        Some(reli / primary)
    } else {
        Some(primary / reli)
    }
}

/// For each interval if both observers record the exact the same thing score 1, otherwise score 0.
/// Returns the number of matching intervals divided by the total intervals, or None if there are no intervals.
pub fn exact_interval_agreement(
    max_time: f32,
    interval: f32,
    key: &Key,
    primary: &Timeline,
    reli: &Timeline,
) -> Option<f32> {
    let mut time = interval;

    let mut primary = primary.single_key_times(key).peekable();
    let mut reli = reli.single_key_times(key).peekable();

    let mut matching_intervals = 0.0;
    let mut total_intervals = 0.0;
    while time <= max_time {
        let mut pctr = 0.0;
        while primary.next_if(|x| x <= &time).is_some() {
            pctr += 1.0;
        }
        let mut rctr = 0.0;
        while reli.next_if(|x| x <= &time).is_some() {
            rctr += 1.0;
        }

        if pctr == rctr {
            matching_intervals += 1.0;
        }
        total_intervals += 1.0;

        time += interval;
    }

    if total_intervals == 0.0 {
        None
    } else {
        Some(matching_intervals / total_intervals)
    }
}

/// For each interval use the lower number recorded divided by the higher number recorded as the score (score 1 if both are zero).
/// Returns the mean score, or None if there are no intervals.
pub fn partial_interval_agreement(
    max_time: f32,
    interval: f32,
    key: &Key,
    primary: &Timeline,
    reli: &Timeline,
) -> Option<f32> {
    let mut time = interval;

    let mut primary = primary.single_key_times(key).peekable();
    let mut reli = reli.single_key_times(key).peekable();

    let mut score = 0.0;
    let mut max_score = 0.0;
    while time <= max_time {
        let mut pctr = 0.0;
        while primary.next_if(|x| x <= &time).is_some() {
            pctr += 1.0;
        }
        let mut rctr = 0.0;
        while reli.next_if(|x| x <= &time).is_some() {
            rctr += 1.0;
        }

        score += ratio_agreement(pctr, rctr).unwrap_or(1.0);
        max_score += 1.0;

        time += interval;
    }

    if max_score == 0.0 {
        None
    } else {
        Some(score / max_score)
    }
}

/// For each interval if both observers recorded at least one response (or both recorded zero) score 1, otherwise score 0.
/// Returns the number of matching intervals divided by the total intervals, or None if there are no intervals.
pub fn total_interval_agreement(
    max_time: f32,
    interval: f32,
    key: &Key,
    primary: &Timeline,
    reli: &Timeline,
) -> Option<f32> {
    let mut time = interval;

    let mut primary = primary.single_key_times(key).peekable();
    let mut reli = reli.single_key_times(key).peekable();

    let mut matching_intervals = 0.0;
    let mut total_intervals = 0.0;
    while time <= max_time {
        let mut pctr = 0.0;
        while primary.next_if(|x| x <= &time).is_some() {
            pctr += 1.0;
        }
        let mut rctr = 0.0;
        while reli.next_if(|x| x <= &time).is_some() {
            rctr += 1.0;
        }

        if pctr == 0.0 && rctr == 0.0 {
            matching_intervals += 1.0;
        } else if pctr > 0.0 && rctr > 0.0 {
            matching_intervals += 1.0;
        }
        total_intervals += 1.0;

        time += interval;
    }

    if total_intervals == 0.0 {
        None
    } else {
        Some(matching_intervals / total_intervals)
    }
}

/// As total_interval_agreement but ignore intervals where NIETHER observer recorded an event.
/// Returns the number of matching intervals divided by the total intervals considered, or None if there are no intervals.
pub fn occurrence_interval_agreement(
    max_time: f32,
    interval: f32,
    key: &Key,
    primary: &Timeline,
    reli: &Timeline,
) -> Option<f32> {
    let mut time = interval;

    let mut primary = primary.single_key_times(key).peekable();
    let mut reli = reli.single_key_times(key).peekable();

    let mut matching_intervals = 0.0;
    let mut total_intervals = 0.0;
    while time <= max_time {
        let mut pctr = 0.0;
        while primary.next_if(|x| x <= &time).is_some() {
            pctr += 1.0;
        }
        let mut rctr = 0.0;
        while reli.next_if(|x| x <= &time).is_some() {
            rctr += 1.0;
        }

        time += interval;

        if pctr == 0.0 && rctr == 0.0 {
            continue;
        } else if pctr > 0.0 && rctr > 0.0 {
            matching_intervals += 1.0;
        }

        total_intervals += 1.0;
    }

    if total_intervals == 0.0 {
        None
    } else {
        Some(matching_intervals / total_intervals)
    }
}

/// As total_interval_agreement but ignore intervals where BOTH observers recorded at least one event.
/// Returns the number of matching intervals divided by the total intervals considered, or None if there are no intervals.
pub fn nonoccurrence_interval_agreement(
    max_time: f32,
    interval: f32,
    key: &Key,
    primary: &Timeline,
    reli: &Timeline,
) -> Option<f32> {
    let mut time = interval;

    let mut primary = primary.single_key_times(key).peekable();
    let mut reli = reli.single_key_times(key).peekable();

    let mut matching_intervals = 0.0;
    let mut total_intervals = 0.0;
    while time <= max_time {
        let mut pctr = 0.0;
        while primary.next_if(|x| x <= &time).is_some() {
            pctr += 1.0;
        }
        let mut rctr = 0.0;
        while reli.next_if(|x| x <= &time).is_some() {
            rctr += 1.0;
        }

        time += interval;

        if pctr == 0.0 && rctr == 0.0 {
            matching_intervals += 1.0;
        } else if pctr > 0.0 && rctr > 0.0 {
            continue;
        }

        total_intervals += 1.0;
    }

    if total_intervals == 0.0 {
        None
    } else {
        Some(matching_intervals / total_intervals)
    }
}

/// Percentage of time that both timelines had the key active.
pub fn overlap_of_durations(key: &Key, primary: &Timeline, reli: &Timeline) -> f32 {
    let mut v = primary
        .single_key_times(key)
        .map(|t| ('p', t))
        .collect_vec();
    v.extend(reli.single_key_times(key).map(|t| ('r', t)));
    v.sort_by(|a, b| a.1.total_cmp(&b.1));

    let mut p_on = false;
    let mut r_on = false;
    let mut overlap_started = 0.0;
    let mut not_overlap_started = 0.0;
    let mut overlap = 0.0;
    let mut not_overlap = 0.0;

    for (k, t) in v.into_iter() {
        if k == 'p' {
            p_on = !p_on;
        }
        if k == 'r' {
            r_on = !r_on;
        }
        if p_on && r_on {
            overlap_started = t;
        } else {
            overlap += t - overlap_started;
        }
        if p_on ^ r_on {
            not_overlap_started = t;
        } else {
            not_overlap = t - not_overlap_started;
        }
    }

    if overlap == 0.0 && not_overlap == 0.0 {
        return 1.0;
    } else {
        overlap / (overlap + not_overlap)
    }
}
