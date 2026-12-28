//! Convert a computer's wall-clock deadline before it reaches the phone's steady clock.

use sentences::{Piece, Sentence, TimeForm};

pub(super) fn of(mut sentence: Sentence, clock_ahead: Option<i64>) -> Sentence {
    for piece in &mut sentence.pieces {
        if let Piece::Time {
            at,
            form: TimeForm::Left,
        } = *piece
        {
            *piece = clock_ahead.map_or(
                Piece::Time {
                    at,
                    form: TimeForm::Moment,
                },
                |ahead| Piece::Countdown {
                    until: at.saturating_sub(ahead),
                },
            );
        }
    }
    sentence
}

#[test]
fn a_countdown_does_not_treat_a_unix_time_as_a_steady_time() {
    let at = 1_800_000_005_000;
    let time = Sentence {
        language: sentences::Language::German,
        pieces: vec![Piece::Time {
            at,
            form: TimeForm::Left,
        }],
    };
    let countdown = of(time.clone(), Some(1_800_000_000_000));
    assert_eq!(countdown.pieces, [Piece::Countdown { until: 5_000 }]);
    assert_eq!(countdown.language, sentences::Language::German);
    assert_eq!(
        of(time, None).pieces,
        [Piece::Time {
            at,
            form: TimeForm::Moment
        }]
    );
}
