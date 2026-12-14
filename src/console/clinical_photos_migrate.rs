use laravel::config::filesystems::LocalDisk;
use laravel::console::{Console, command};
use laravel::storage;
use laravel::stream::StreamExt;

use crate::actions::clinical::clinical_photo_filename;

/// Moves legacy clinical photo files out of the public directory.
#[command("clinical:photos-migrate")]
pub async fn migrate(console: &mut Console) -> laravel::Result<()> {
    let source_path = laravel::config().app.public_path("uploads/clinical");
    if !source_path.try_exists()? {
        console.info("Tidak ada direktori foto klinis lama.");
        return Ok(());
    }

    let public = storage::build(LocalDisk::new(source_path))?;
    let private = storage::disk("local")?;
    let mut moved = 0;
    let mut files = public.all_files("");
    while let Some(entry) = files.next().await {
        let filename = entry?;
        let target = format!("clinical/{filename}");
        if clinical_photo_filename(&target).is_none() {
            return Err(laravel::Error::msg(
                "Ada nama file lama yang tidak dapat dikenali. Periksa direktori sumber.",
            ));
        }
        let original = public.get(&filename).await?;
        if !private.exists(&target).await? {
            private.put(&target, original.clone()).await?;
        }
        if private.get(&target).await? != original {
            return Err(laravel::Error::msg(
                "Isi file sumber dan tujuan berbeda. File sumber dipertahankan.",
            ));
        }
        public.delete(&filename).await?;
        moved += 1;
    }
    console.success(format!("{moved} foto klinis dipindahkan ke storage privat."));
    Ok(())
}
