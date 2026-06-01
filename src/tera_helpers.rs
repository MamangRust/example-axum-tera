use axum::response::Html;
use tera::{Context, Result as TeraResult, Tera};

#[derive(Debug)]
pub struct TeraTemplate {
    pub tera: Tera,
}

impl TeraTemplate {
    pub fn new() -> Result<Self, tera::Error> {
        let mut tera = Tera::new("templates/**/*")?;

        tera.register_function("has_permission", Box::new(has_permission_fn));

        Ok(TeraTemplate { tera })
    }

    pub fn render(
        &self,
        template_name: &str,
        context: &Context,
    ) -> Result<Html<String>, tera::Error> {
        match self.tera.render(template_name, context) {
            Ok(rendered) => Ok(Html(rendered)),
            Err(e) => {
                eprintln!("Tera Rendering Error ({}): {:?}", template_name, e);
                Err(e)
            }
        }
    }
}

fn has_permission_fn(
    args: &std::collections::HashMap<String, tera::Value>,
) -> TeraResult<tera::Value> {
    if let (Some(permissions), Some(permission)) = (args.get("permissions"), args.get("permission"))
    {
        if let (tera::Value::Array(perm_list), tera::Value::String(perm_str)) =
            (permissions, permission)
        {
            let has_perm = perm_list.iter().any(|p| {
                if let tera::Value::String(p_str) = p {
                    p_str == perm_str
                } else {
                    false
                }
            });
            return Ok(tera::Value::Bool(has_perm));
        }
    }
    Ok(tera::Value::Bool(false))
}
