use laravel::prelude::*;

use crate::actions::incidents;
use crate::models::{Incident, User};

pub async fn store(Authenticated(user): Authenticated<User>, incident: Incident) -> laravel::Result<Redirect> {
    incidents::acknowledge(&user, incident).await?;

    Ok(Redirect::back().with("status", "Incident acknowledged. Escalation stopped."))
}
