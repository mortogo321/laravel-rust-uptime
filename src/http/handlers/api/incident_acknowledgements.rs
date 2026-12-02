use laravel::prelude::*;

use crate::actions::incidents;
use crate::models::{Incident, User};

pub async fn store(Authenticated(user): Authenticated<User>, incident: Incident) -> laravel::Result<Json<Incident>> {
    let incident = incidents::acknowledge(&user, incident).await?;

    Ok(Json(incident))
}
