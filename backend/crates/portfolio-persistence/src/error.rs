use portfolio_domain::DomainError;

/// Translates driver errors into domain errors, like Spring's
/// `DataAccessException` translation. Constraint violations become client
/// errors; everything else is a storage failure.
pub(crate) fn db_error(error: sqlx::Error) -> DomainError {
    if let sqlx::Error::Database(db) = &error {
        let constraint = db.constraint().unwrap_or("constraint").to_owned();
        if db.is_unique_violation() {
            return DomainError::Conflict(format!("a record with the same value already exists ({constraint})"));
        }
        if db.is_foreign_key_violation() {
            return DomainError::invalid(constraint, "references a record that does not exist");
        }
        if db.is_check_violation() {
            return DomainError::invalid(constraint, "violates a database rule");
        }
    }
    DomainError::repository(error)
}

/// A stored value the domain does not recognise (e.g. an enum code added to
/// the database but not to the code). Indicates drift, so it is a 500.
pub(crate) fn corrupt(error: impl std::error::Error + Send + Sync + 'static) -> DomainError {
    DomainError::repository(error)
}
