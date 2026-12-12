use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{Modify, OpenApi};

use crate::controller::{
    documents, experience, health, links, profile, projects, publications, research, snapshot,
};

/// The API contract, generated from the controllers and DTOs.
#[derive(Debug, OpenApi)]
#[openapi(
    info(
        title = "Portfolio API",
        description = "Content API for the portfolio site. Public endpoints return published \
                       content; `/api/v1/admin/...` endpoints require the admin bearer token."
    ),
    paths(
        health::live,
        health::ready,
        profile::get_profile,
        profile::save_profile,
        snapshot::get_snapshot,
        links::list_published, links::get_published,
        links::list_all, links::create, links::update, links::delete,
        research::list_published, research::get_published,
        research::list_all, research::create, research::update, research::delete,
        projects::list_published, projects::get_published,
        projects::list_all, projects::create, projects::update, projects::delete,
        experience::list_published, experience::get_published,
        experience::list_all, experience::create, experience::update, experience::delete,
        publications::list_published, publications::get_published,
        publications::list_all, publications::create, publications::update, publications::delete,
        documents::list_published, documents::get_published,
        documents::list_all, documents::create, documents::update, documents::delete,
    ),
    modifiers(&BearerSecurity),
    tags(
        (name = "profile", description = "The site owner's profile"),
        (name = "links", description = "External profiles: GitHub, LinkedIn, Google Scholar, ORCID, ..."),
        (name = "research", description = "Research work"),
        (name = "projects", description = "Engineering and course projects"),
        (name = "experience", description = "Roles and positions"),
        (name = "publications", description = "Papers, preprints, theses, posters"),
        (name = "documents", description = "Research / teaching statements, CVs"),
        (name = "snapshot", description = "All published content for the frontend build"),
        (name = "health", description = "Liveness and readiness probes"),
    )
)]
pub struct ApiDoc;

#[derive(Debug)]
struct BearerSecurity;

impl Modify for BearerSecurity {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "bearer",
            SecurityScheme::Http(HttpBuilder::new().scheme(HttpAuthScheme::Bearer).build()),
        );
    }
}
