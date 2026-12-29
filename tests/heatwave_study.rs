//! Independent arithmetic for the proposed valley v2 balance study.
//! This is separate from the playable receipt experiment.
#[test]
fn paired_signal_worlds() {
    for reserve in [0u32, 12] {
        let mut totals = [[0u32; 4]; 5];
        for on_time in [false, true] {
            for j in 0..8 {
                let local_warning = on_time == (j < 2);
                let final_warning = on_time == (j == 0);
                let informed = if final_warning { 24 } else { 0 };
                let delegated = if local_warning { 30 } else { informed };
                for (row, rental) in totals.iter_mut().zip([30, 24, informed, 0, delegated]) {
                    let both = rental == 0 && on_time;
                    let hours = if both { 0 } else { 48 - rental - reserve };
                    let euros = 55000
                        + if rental > 0 {
                            5000
                        } else if both {
                            45000
                        } else {
                            0
                        };
                    row[0] += hours;
                    row[1] = row[1].max(hours);
                    row[2] += u32::from(both);
                    row[3] += euros;
                }
            }
        }
        let expected = if reserve == 0 {
            [288, 384, 240, 384, 216]
        } else {
            [96, 192, 132, 288, 96]
        };
        assert_eq!(totals.map(|row| row[0]), expected);
        assert_eq!(totals.map(|row| row[1] + reserve), [18, 24, 48, 48, 48]);
        assert_eq!(totals.map(|row| row[2]), [0, 0, 7, 8, 6]);
        assert_eq!(
            totals.map(|row| row[3]),
            [960000, 960000, 1235000, 1240000, 1195000]
        );
    }
}
