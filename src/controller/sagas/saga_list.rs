//! Les sagas : chargement des données et réponse aux messages.

use karbon_ui::intl::t;

use crate::app::music_app::MusicApp;
use crate::commands::library::saga_command;
use crate::models::app::Msg;
use crate::models::layout::Popin;
use crate::models::sagas::*;

impl MusicApp {
    pub(crate) fn sagas_open(&mut self) {
        let Some(library) = self.data.library_id else {
            self.views.sagas = None;
            return;
        };
        if !self
            .views
            .sagas
            .as_ref()
            .is_some_and(|p| p.library_id == library)
        {
            self.views.sagas = Some(SagasPage {
                library_id: library,
                loading: true,
                ..Default::default()
            });
        }
        self.sagas_load();
    }

    /// Relit les sagas et, si l'une est dépliée, ses morceaux.
    pub(crate) fn sagas_load(&mut self) {
        let Some(page) = self.views.sagas.as_ref() else {
            return;
        };
        let library = page.library_id;
        let open = page.open;
        let app = self.backend.app.clone();
        self.backend.call(
            async move {
                saga_command::get_sagas(app.state(), library)
                    .await
                    .unwrap_or_default()
            },
            move |me, sagas| {
                let Some(page) = me.views.sagas.as_mut().filter(|p| p.library_id == library) else {
                    return false;
                };
                page.sagas = sagas;
                page.loading = false;
                true
            },
        );
        if let Some(id) = open {
            self.saga_detail_load(id);
        }
    }

    fn saga_detail_load(&mut self, id: i64) {
        let app = self.backend.app.clone();
        self.backend.call(
            async move { saga_command::get_saga(app.state(), id).await.ok() },
            move |me, detail| {
                let Some(page) = me.views.sagas.as_mut().filter(|p| p.open == Some(id)) else {
                    return false;
                };
                page.detail = detail;
                true
            },
        );
    }

    /// Un morceau commence : la page Sagas ouverte suit le morceau en cours.
    pub(crate) fn sagas_refresh_if_shown(&mut self) {
        if *self.route() == crate::models::app::Route::Library(crate::models::app::Section::Sagas) {
            self.sagas_load();
        }
    }

    /// Lit la saga entière à partir de `path` ; le lecteur reprend lui-même à la position.
    fn saga_play(&mut self, id: i64, path: Option<String>) {
        let app = self.backend.app.clone();
        self.backend.call(
            async move { saga_command::get_saga(app.state(), id).await.ok() },
            move |me, detail| {
                let Some(detail) = detail else { return false };
                let start = path.or_else(|| {
                    me.views
                        .sagas
                        .as_ref()
                        .and_then(|p| p.sagas.iter().find(|s| s.saga.id == id))
                        .and_then(|s| s.current.as_ref().map(|c| c.path.clone()))
                });
                let Some(start) = start.or_else(|| detail.tracks.first().map(|t| t.path.clone()))
                else {
                    return false;
                };
                me.play_tracks_view(detail.tracks, &start);
                true
            },
        );
    }

    fn saga_name(&self, id: i64) -> String {
        self.views
            .sagas
            .as_ref()
            .and_then(|p| p.sagas.iter().find(|s| s.saga.id == id))
            .map(|s| s.saga.name.clone())
            .unwrap_or_default()
    }

    pub(crate) fn sagas_update(&mut self, msg: SagasMsg) -> bool {
        match msg {
            SagasMsg::Resume(id) => self.saga_play(id, None),
            SagasMsg::Play(id, path) => self.saga_play(id, Some(path)),
            SagasMsg::Expand(id) => {
                let Some(page) = self.views.sagas.as_mut() else {
                    return false;
                };
                if page.open == Some(id) {
                    page.open = None;
                    page.detail = None;
                } else {
                    page.open = Some(id);
                    page.detail = None;
                    self.saga_detail_load(id);
                }
            }
            SagasMsg::Finished(id, path, finished) => {
                let app = self.backend.app.clone();
                self.backend.call(
                    async move {
                        let _ =
                            saga_command::set_saga_track_finished(app.state(), id, path, finished)
                                .await;
                    },
                    |me, ()| {
                        me.sagas_load();
                        false
                    },
                );
            }
            SagasMsg::Reset(id) => {
                let name = self.saga_name(id);
                self.open_popin(Popin::confirm(
                    t("saga_view.reset"),
                    t("saga_view.reset_confirm").replace("{name}", &name),
                    t("saga_view.reset"),
                    t("common.cancel"),
                    true,
                    Msg::Sagas(SagasMsg::ResetConfirmed(id)),
                ));
            }
            SagasMsg::ResetConfirmed(id) => {
                let app = self.backend.app.clone();
                self.backend.call(
                    async move {
                        let _ = saga_command::reset_saga(app.state(), id).await;
                    },
                    |me, ()| {
                        me.sagas_load();
                        false
                    },
                );
            }
            SagasMsg::Remove(id) => {
                let name = self.saga_name(id);
                self.open_popin(Popin::confirm(
                    t("saga_view.remove"),
                    t("saga_view.remove_confirm").replace("{name}", &name),
                    t("saga_view.remove"),
                    t("common.cancel"),
                    true,
                    Msg::Sagas(SagasMsg::RemoveConfirmed(id)),
                ));
            }
            SagasMsg::RemoveConfirmed(id) => {
                let name = self.saga_name(id);
                if let Some(page) = self.views.sagas.as_mut().filter(|p| p.open == Some(id)) {
                    page.open = None;
                    page.detail = None;
                }
                let app = self.backend.app.clone();
                self.backend.call(
                    async move { saga_command::remove_saga(app.state(), id).await.is_ok() },
                    move |me, ok| {
                        if ok {
                            me.toast(
                                crate::models::layout::ToastKind::Info,
                                t("library.sagas"),
                                Some(t("saga_view.removed").replace("{name}", &name)),
                            );
                        }
                        me.sagas_load();
                        true
                    },
                );
            }
        }
        true
    }
}
