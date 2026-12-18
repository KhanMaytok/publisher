use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;
use laravel::routing::{Action, resource};

use crate::http::handlers::admin;
use crate::http::handlers::{auth, chapters, feeds, novels};

pub fn routes(route: &mut Router) {
    route.get("/", novels::index);
    route.get("/novelas/{novel}", novels::show);
    route.get("/novelas/{novel}/{chapter}", chapters::show).scope_bindings();
    route.get("/sitemap.xml", feeds::sitemap);
    route.get("/feed.xml", feeds::feed);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
    });

    route.prefix("/admin").middleware(Authenticate).group(|route| {
        // Inside this group `novels` is the admin module; the public one is used above.
        use crate::http::handlers::admin::novels;

        route.get("/", admin::dashboard);
        route.post("/logout", auth::logout);
        route.put("/novels/{novel}/chapters/order", novels::chapters::reorder);
        route.put("/novels/{novel}/chapters/publish", novels::chapters::publish);
        resource!(novels).except([Action::Show]);
        resource!(novels::chapters).scope_bindings();
    });

    route.fallback(async || laravel::abort(404));
}
