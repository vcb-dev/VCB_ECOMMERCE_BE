use crate::entity::article;
use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArticleSection {
    pub heading: String,
    pub body: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArticleCard {
    pub slug: String,
    pub title: String,
    pub description: String,
    pub date_published: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArticleRecord {
    pub slug: String,
    pub title: String,
    pub description: String,
    pub date_published: String,
    pub date_modified: String,
    pub author: String,
    pub sections: Vec<ArticleSection>,
}

fn json_sections(value: &serde_json::Value) -> Vec<ArticleSection> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| {
            Some(ArticleSection {
                heading: item.get("heading")?.as_str()?.to_string(),
                body: item.get("body")?.as_str()?.to_string(),
            })
        })
        .collect()
}

pub fn map_card(row: article::Model) -> ArticleCard {
    ArticleCard {
        slug: row.slug,
        title: row.title,
        description: row.description,
        date_published: row.date_published.to_string(),
    }
}

pub fn map_record(row: article::Model) -> ArticleRecord {
    ArticleRecord {
        slug: row.slug,
        title: row.title,
        description: row.description,
        date_published: row.date_published.to_string(),
        date_modified: row.date_modified.to_string(),
        author: row.author,
        sections: json_sections(&row.sections),
    }
}
