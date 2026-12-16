use laravel::db::{self, Builder};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, Sometimes};
use serde::Serialize;
use serde_json::{Value, json};

use super::AdminUser;
use crate::admin_fields::TextField;
use crate::admin_form::AdminSection;
use crate::admin_list::{self, AdminList, CellInput};
use crate::models::Role;

impl AdminSection for AdminUser {
    const SECTION: &'static str = "adminusers";
    const PAGE_TITLE: &'static str = "Admin";

    fn id(&self) -> u64 {
        self.id
    }

    async fn find_with_title(id: u64) -> laravel::Result<Self> {
        Self::find_or_fail(id).await
    }

    fn title(&self) -> &str {
        &self.email
    }

    async fn delete_record(self) -> laravel::Result<()> {
        db::transaction(async |_| {
            self.ensure_removable().await?;
            self.delete().await
        })
        .await
    }
}

#[laravel::query]
#[derive(Serialize)]
pub struct AdminUserFilters {}

impl AdminList for AdminUser {
    type CellInput = AdminUserCell;
    type Filters = AdminUserFilters;
    type Page = ();

    fn list_query(user: &AdminUser) -> Builder<Self> {
        let query = Self::with_roles();
        if user.is_su() {
            query
        } else {
            query.doesnt_have_where(Self::roles, Role::name.eq(Role::SU))
        }
    }

    async fn list_page(_: &[Self]) -> laravel::Result<()> {
        Ok(())
    }

    fn filter(query: Builder<Self>, _: &str, _: &Self::Filters) -> Builder<Self> {
        query
    }

    fn cell(&self, key: &str, _: &()) -> laravel::Result<Value> {
        Ok(match key {
            "id" => json!(self.id),
            "roles" => json!(
                self.roles
                    .iter()
                    .map(|role| role.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            "email" => json!(self.email),
            "first_name" => json!(self.first_name),
            "last_name" => json!(self.last_name),
            "is_active" => json!(self.is_active),
            "created_at" => admin_list::date(&self.created_at)?,
            "updated_at" => admin_list::date(&self.updated_at)?,
            _ => Value::Null,
        })
    }

    async fn authorize_targets(user: &AdminUser, ids: &[u64]) -> laravel::Result<()> {
        if !user.is_su()
            && Self::query()
                .filter(Self::id.is_in(ids))
                .has_where(Self::roles, Role::name.eq(Role::SU))
                .exists()
                .await?
        {
            laravel::abort!(403);
        }
        Ok(())
    }

    async fn change(mut self, change: UserChange) -> laravel::Result<()> {
        match change {
            UserChange::Active(active) => {
                db::transaction(async |_| {
                    if !active {
                        self.ensure_removable().await?;
                    }
                    update!(self { is_active: active }).await?;
                    Ok(())
                })
                .await?
            }
            UserChange::FirstName(value) => {
                let name = NAME
                    .validate_required("first_name", value, "list.firstNameRequired")
                    .await?;
                update!(self { first_name: name }).await?;
            }
            UserChange::LastName(value) => {
                let name = NAME
                    .validate_required("last_name", value, "list.lastNameRequired")
                    .await?;
                update!(self { last_name: name }).await?;
            }
            UserChange::Email(value) => {
                let email = Self::normalize_email(&value.unwrap_or_default());
                let input = serde_json::Map::from_iter([("email".to_owned(), json!(email))]);
                Rules::new()
                    .field(
                        "email",
                        [
                            Rule::required().message("list.emailInvalid"),
                            Rule::email().message("list.emailInvalid"),
                            Rule::max_length(255),
                            Rule::unique(Self::email)
                                .ignore(self.id)
                                .message("list.emailTaken")
                                .into(),
                        ],
                    )
                    .validate(&input)
                    .await?;
                update!(self { email: email }).await?;
            }
        }
        Ok(())
    }

    async fn selected(ids: &[u64]) -> laravel::Result<Vec<Self>> {
        Self::query().filter(Self::id.is_in(ids)).get().await
    }
}

impl AdminUser {
    async fn ensure_removable(&self) -> laravel::Result<()> {
        // Serialize competing deletions and deactivations on the same role row.
        let su = Role::su().lock_for_update().first_or_fail().await?;
        let active = || Self::active().has_where(Self::roles, Role::id.eq(su.id));
        if active().filter(Self::id.eq(self.id)).exists().await?
            && !active().filter(Self::id.ne(self.id)).exists().await?
        {
            laravel::abort!(403);
        }
        Ok(())
    }
}

const NAME: TextField = TextField {
    required: true,
    max_length: Some(255),
};

#[laravel::input]
#[validate(anyone)]
pub struct AdminUserCell {
    first_name: Sometimes<Option<String>>,
    last_name: Sometimes<Option<String>>,
    email: Sometimes<Option<String>>,
    is_active: Option<bool>,
}

pub enum UserChange {
    FirstName(Option<String>),
    LastName(Option<String>),
    Email(Option<String>),
    Active(bool),
}

impl CellInput for AdminUserCell {
    type Change = UserChange;
    fn resolve(self) -> laravel::Result<(&'static str, UserChange)> {
        use Sometimes::{Missing, Present};
        Ok(match (self.first_name, self.last_name, self.email, self.is_active) {
            (Present(name), Missing, Missing, None) => ("first_name", UserChange::FirstName(name)),
            (Missing, Present(name), Missing, None) => ("last_name", UserChange::LastName(name)),
            (Missing, Missing, Present(email), None) => ("email", UserChange::Email(email)),
            (Missing, Missing, Missing, Some(active)) => ("is_active", UserChange::Active(active)),
            _ => laravel::abort!(403),
        })
    }
}
