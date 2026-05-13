use common::repo::UserRepository;
use std::sync::Arc;
use tokio_cron_scheduler::{Job, JobScheduler};

pub async fn start_background_jobs(
    user_repo: Arc<dyn UserRepository>,
) -> Result<JobScheduler, Box<dyn std::error::Error>> {
    let scheduler = JobScheduler::new().await?;

    // Reset AI explanation counts — daily at midnight UTC
    let reset_ai_repo = user_repo.clone();
    let reset_ai = Job::new_async("0 0 0 * * *", move |_uuid, _lock| {
        let repo = reset_ai_repo.clone();
        Box::pin(async move {
            match repo.reset_ai_explanation_count().await {
                Ok(()) => tracing::info!("Reset AI explanation counts"),
                Err(e) => tracing::error!("Failed to reset AI counts: {e}"),
            }
        })
    })?;
    scheduler.add(reset_ai).await?;

    // Reset translation counts — daily at midnight UTC
    let reset_tr_repo = user_repo.clone();
    let reset_tr = Job::new_async("0 0 0 * * *", move |_uuid, _lock| {
        let repo = reset_tr_repo.clone();
        Box::pin(async move {
            match repo.reset_translation_count().await {
                Ok(()) => tracing::info!("Reset translation counts"),
                Err(e) => tracing::error!("Failed to reset translation counts: {e}"),
            }
        })
    })?;
    scheduler.add(reset_tr).await?;

    // Delete unconfirmed users — every 24 hours
    let cleanup_repo = user_repo.clone();
    let cleanup = Job::new_async("0 0 0 * * *", move |_uuid, _lock| {
        let repo = cleanup_repo.clone();
        Box::pin(async move {
            match repo.delete_unconfirmed_expired().await {
                Ok(()) => tracing::info!("Cleaned up unconfirmed users"),
                Err(e) => tracing::error!("Failed to clean up unconfirmed users: {e}"),
            }
        })
    })?;
    scheduler.add(cleanup).await?;

    scheduler.start().await?;
    tracing::info!("Background jobs started");
    Ok(scheduler)
}
