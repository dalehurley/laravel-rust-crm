use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{auth, companies, contacts, dashboard, deals, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show);
        route.post("/login", auth::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/crm", dashboard::show);
        route.get("/crm/companies", companies::index);
        route.post("/crm/companies", companies::store);
        route.get("/crm/contacts", contacts::index);
        route.post("/crm/contacts", contacts::store);
        route.patch("/crm/contacts/{id}", contacts::update);
        route.delete("/crm/contacts/{id}", contacts::destroy);
        route.get("/crm/deals", deals::index);
        route.post("/crm/deals", deals::store);
        route.patch("/crm/deals/{id}", deals::update);
        route.post("/logout", auth::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
