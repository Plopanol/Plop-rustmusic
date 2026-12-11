//! Les sagas : ce qu'affichent leurs gabarits, bâti depuis l'état de la page.

use std::collections::HashMap;

use karbon_ui::intl;
use karbon_ui::intl::t;

use crate::app::music_app::MusicApp;
use crate::entity::library::saga::{SagaDetail, SagaProgress, SagaView};
use crate::models::sagas::*;

/// « 1:03:20 », « 42:10 » : les morceaux d'une saga dépassent souvent l'heure.
pub(crate) fn hms(seconds: f64) -> String {
    let v = seconds.max(0.).floor() as u64;
    let (h, m, s) = (v / 3600, (v % 3600) / 60, v % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

fn percent(part: f64, whole: f64) -> f32 {
    if whole > 0. {
        ((part / whole) * 100.).clamp(0., 100.) as f32
    } else {
        0.
    }
}

fn card(
    saga: &SagaView,
    detail: Option<&SagaDetail>,
    expanded: bool,
    playing: Option<&str>,
) -> SagaCard {
    let completed = saga.track_count > 0 && saga.current.is_none();
    let status = match &saga.current {
        _ if completed => t("saga_view.completed"),
        Some(c) => {
            let mut s = format!("{}/{} · {}", c.index + 1, saga.track_count, c.title);
            if c.position > 0. {
                s.push_str(&format!(
                    " · {} / {}",
                    hms(c.position),
                    hms(c.duration.unwrap_or(0.))
                ));
            }
            s
        }
        None => t("saga_view.no_tracks"),
    };
    let started = saga.current.as_ref().is_some_and(|c| c.position > 0.) || saga.finished_count > 0;
    let pct = percent(saga.listened_duration, saga.total_duration);
    let stats = format!(
        "{} · {} / {}",
        t("saga_view.tracks_done")
            .replace("{done}", &intl::number(saga.finished_count as i64))
            .replace("{total}", &intl::number(saga.track_count as i64)),
        intl::duration(saga.listened_duration),
        intl::duration(saga.total_duration),
    );
    let rows = detail.filter(|_| expanded).map(|d| {
        let by_path: HashMap<&str, &SagaProgress> =
            d.progress.iter().map(|p| (p.path.as_str(), p)).collect();
        d.tracks
            .iter()
            .enumerate()
            .map(|(i, track)| {
                let p = by_path.get(track.path.as_str());
                let finished = p.is_some_and(|p| p.finished);
                let started = p.filter(|p| !p.finished && p.position > 0.);
                let duration = track.duration.unwrap_or(0.);
                SagaRow {
                    number: (i + 1).to_string(),
                    title: track.title.clone(),
                    path: track.path.clone(),
                    finished,
                    playing: playing == Some(track.path.as_str()),
                    progress: started.map(|p| percent(p.position, duration)),
                    time: match started {
                        Some(p) => format!("{} / {}", hms(p.position), hms(duration)),
                        None => hms(duration),
                    },
                }
            })
            .collect()
    });
    SagaCard {
        id: saga.saga.id,
        name: saga.saga.name.clone(),
        path: saga.saga.path.clone(),
        cover: saga.cover.clone(),
        status,
        completed,
        can_resume: saga.current.is_some(),
        resume_label: t(if started {
            "saga_view.resume"
        } else {
            "saga_view.start"
        }),
        percent: pct,
        percent_label: format!("{} %", pct.round() as i64),
        stats,
        expanded,
        rows,
    }
}

impl MusicApp {
    pub fn sagas_view(&self) -> Option<SagasView> {
        let page = self.views.sagas.as_ref()?;
        let playing = self.data.player.path.as_deref();
        let cards = page
            .sagas
            .iter()
            .map(|s| {
                let expanded = page.open == Some(s.saga.id);
                card(
                    s,
                    page.detail.as_ref().filter(|d| d.saga.id == s.saga.id),
                    expanded,
                    playing,
                )
            })
            .collect();
        Some(SagasView {
            loading: page.loading,
            cards,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_tracks_show_hours() {
        assert_eq!(hms(3800.), "1:03:20");
        assert_eq!(hms(2530.4), "42:10");
        assert_eq!(hms(-3.), "0:00");
    }
}
