use laravel::model::create;
use laravel::str::Uuid;

use crate::models::{Branch, Role, User, UserBranch, UserRole};

pub async fn seed_local_dev_users(company_id: Uuid) -> laravel::Result<()> {
    let env = &laravel::config().app.env;
    if !env.is_local() && env.to_string() != "testing" {
        return Ok(());
    }

    let cerme = Branch::query()
        .filter(Branch::company_id.eq(company_id) & Branch::code.eq("01"))
        .first()
        .await?;

    let Some(cerme_branch) = cerme else {
        return Ok(());
    };

    let dev_accounts = [
        (
            "Admin Klinik (Local)",
            "admin.cerme",
            "admin.cerme@rahmie.local",
            "super_admin",
        ),
        (
            "Resepsionis Cerme (Local)",
            "resepsionis.cerme",
            "resepsionis.cerme@rahmie.local",
            "resepsionis",
        ),
        (
            "Dokter Cerme (Local)",
            "dokter.cerme",
            "dokter.cerme@rahmie.local",
            "dokter",
        ),
        (
            "Apoteker Cerme (Local)",
            "apotek.cerme",
            "apotek.cerme@rahmie.local",
            "apoteker",
        ),
        (
            "Kasir Cerme (Local)",
            "kasir.cerme",
            "kasir.cerme@rahmie.local",
            "kasir",
        ),
        (
            "Gudang Cerme (Local)",
            "gudang.cerme",
            "gudang.cerme@rahmie.local",
            "gudang_pusat",
        ),
    ];

    for (name, username, email, role_code) in dev_accounts {
        let user = if let Some(existing) = User::query().filter(User::email.eq(email)).first().await? {
            existing
        } else {
            create!(User {
                company_id: Some(company_id),
                default_branch_id: Some(cerme_branch.id),
                name,
                username,
                email,
                email_verified_at: Some(laravel::now()),
                password: "password",
            })
            .await?
        };

        let has_branch = UserBranch::query()
            .filter(UserBranch::user_id.eq(user.id) & UserBranch::branch_id.eq(cerme_branch.id))
            .first()
            .await?
            .is_some();

        if !has_branch {
            create!(UserBranch {
                user_id: user.id,
                branch_id: cerme_branch.id,
                is_default: true,
                created_at: laravel::now(),
            })
            .await?;
        }

        if let Some(role) = Role::query()
            .filter(Role::company_id.eq(company_id) & Role::code.eq(role_code))
            .first()
            .await?
        {
            let has_role = UserRole::query()
                .filter(UserRole::user_id.eq(user.id) & UserRole::role_id.eq(role.id))
                .first()
                .await?
                .is_some();

            if !has_role {
                create!(UserRole {
                    user_id: user.id,
                    role_id: role.id,
                    created_at: laravel::now(),
                })
                .await?;
            }
        }
    }

    Ok(())
}
