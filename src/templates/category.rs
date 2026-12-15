use askama::Template;

use super::listing::PostLink;
use super::{CategoryRow, PageContext, Site};
use crate::categories::Category;
use crate::render::RenderedPost;

#[derive(Template)]
#[template(path = "category.html")]
struct CategoryTemplate<'a, 'site> {
    page: PageContext<'a, 'site>,
    category_rows: Vec<CategoryRow<'a>>,
    posts: Vec<PostLink<'a>>,
}

impl<'site> Site<'site> {
    pub fn category<'a>(
        &'a self,
        all_categories: &'a [Category],
        category: &'a Category,
        all_posts: &'a [RenderedPost],
    ) -> String {
        let current = category.path.last().unwrap();
        let title = category
            .path
            .iter()
            .map(|segment| segment.label.as_str())
            .collect::<Vec<_>>()
            .join(" / ");
        let indices = category.all_post_indices();
        let posts = indices.iter().map(|&index| &all_posts[index]);

        CategoryTemplate {
            page: self.page(&current.url, &title),
            category_rows: self.category_rows(all_categories, &category.path, all_posts.len()),
            posts: self.post_links(posts, category.path.len()),
        }
        .render()
        .unwrap()
    }
}
