//! REST controllers.

mod crud;
pub mod health;
pub mod openapi_doc;
pub mod profile;
pub mod snapshot;

use crud::crud_controller;

crud_controller! {
    module: links,
    service: links,
    domain: ProfileLink,
    request: LinkRequest,
    response: LinkResponse,
    tag: "links",
    public: "/api/v1/links",
    public_item: "/api/v1/links/{id}",
    admin: "/api/v1/admin/links",
    admin_item: "/api/v1/admin/links/{id}",
}

crud_controller! {
    module: research,
    service: research,
    domain: Research,
    request: ResearchRequest,
    response: ResearchResponse,
    tag: "research",
    public: "/api/v1/research",
    public_item: "/api/v1/research/{id}",
    admin: "/api/v1/admin/research",
    admin_item: "/api/v1/admin/research/{id}",
}

crud_controller! {
    module: projects,
    service: projects,
    domain: Project,
    request: ProjectRequest,
    response: ProjectResponse,
    tag: "projects",
    public: "/api/v1/projects",
    public_item: "/api/v1/projects/{id}",
    admin: "/api/v1/admin/projects",
    admin_item: "/api/v1/admin/projects/{id}",
}

crud_controller! {
    module: experience,
    service: experience,
    domain: Experience,
    request: ExperienceRequest,
    response: ExperienceResponse,
    tag: "experience",
    public: "/api/v1/experience",
    public_item: "/api/v1/experience/{id}",
    admin: "/api/v1/admin/experience",
    admin_item: "/api/v1/admin/experience/{id}",
}

crud_controller! {
    module: publications,
    service: publications,
    domain: Publication,
    request: PublicationRequest,
    response: PublicationResponse,
    tag: "publications",
    public: "/api/v1/publications",
    public_item: "/api/v1/publications/{id}",
    admin: "/api/v1/admin/publications",
    admin_item: "/api/v1/admin/publications/{id}",
}

crud_controller! {
    module: documents,
    service: documents,
    domain: Document,
    request: DocumentRequest,
    response: DocumentResponse,
    tag: "documents",
    public: "/api/v1/documents",
    public_item: "/api/v1/documents/{id}",
    admin: "/api/v1/admin/documents",
    admin_item: "/api/v1/admin/documents/{id}",
}
