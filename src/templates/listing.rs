use askama::Template;

use super::{CategoryLink, CategoryRow, PageContext, Site, chronological_posts};
use crate::categories::Category;
use crate::render::RenderedPost;

const HOME_POST_LIMIT: usize = 7;

pub struct PostLink<'a> {
    pub href: String,
    pub title: &'a str,
    pub published: String,
    pub published_date: String,
    pub published_short: String,
    pub description: Option<&'a str>,
    pub categories: Vec<CategoryLink<'a>>,
    pub pinned: bool,
    pub repost: bool,
    pub draft: bool,
}

struct ArchiveYear<'a> {
    year: i32,
    posts: Vec<PostLink<'a>>,
}

#[derive(Template)]
#[template(path = "home.html")]
struct HomeTemplate<'a, 'site> {
    page: PageContext<'a, 'site>,
    posts: Vec<PostLink<'a>>,
    has_more: bool,
}

#[derive(Template)]
#[template(path = "archive.html")]
struct ArchiveTemplate<'a, 'site> {
    page: PageContext<'a, 'site>,
    years: Vec<ArchiveYear<'a>>,
}

#[derive(Template)]
#[template(path = "posts.html")]
struct PostsTemplate<'a, 'site> {
    page: PageContext<'a, 'site>,
    category_rows: Vec<CategoryRow<'a>>,
    posts: Vec<PostLink<'a>>,
}

impl<'site> Site<'site> {
    pub fn home(&self, posts: &[RenderedPost]) -> String {
        HomeTemplate {
            page: self.page("", &self.metadata.title),
            posts: self.post_links(posts.iter().take(HOME_POST_LIMIT), 0),
            has_more: posts.len() > HOME_POST_LIMIT,
        }
        .render()
        .unwrap()
    }

    pub fn archive<'a>(&'a self, posts: &'a [RenderedPost]) -> String {
        let mut years = Vec::<ArchiveYear<'a>>::new();
        for post in chronological_posts(posts) {
            let year = post.article.published.year();
            let link = self.post_link(post, 0);

            if let Some(group) = years.last_mut()
                && group.year == year
            {
                group.posts.push(link);
            } else {
                years.push(ArchiveYear {
                    year,
                    posts: vec![link],
                });
            }
        }

        ArchiveTemplate {
            page: self.page("archive.html", "Archive"),
            years,
        }
        .render()
        .unwrap()
    }

    pub fn posts<'a>(&'a self, categories: &'a [Category], posts: &'a [RenderedPost]) -> String {
        PostsTemplate {
            page: self.page("posts.html", "Posts"),
            category_rows: self.category_rows(categories, &[], posts.len()),
            posts: self.post_links(posts, 0),
        }
        .render()
        .unwrap()
    }

    pub fn post_links<'a>(
        &self,
        posts: impl IntoIterator<Item = &'a RenderedPost>,
        category_depth: usize,
    ) -> Vec<PostLink<'a>> {
        posts
            .into_iter()
            .map(|post| self.post_link(post, category_depth))
            .collect()
    }

    fn post_link<'a>(&self, post: &'a RenderedPost, category_depth: usize) -> PostLink<'a> {
        PostLink {
            href: self.href(&post.path.url),
            title: &post.article.title.html,
            published: crate::date_time::rfc3339(post.article.published),
            published_date: crate::date_time::medium(post.article.published),
            published_short: crate::date_time::short(post.article.published),
            description: post
                .description
                .as_ref()
                .map(|description| description.text.as_str())
                .filter(|text| !text.is_empty()),
            categories: self.category_links(&post.path.categories[category_depth..]),
            pinned: post.pinned,
            repost: post.repost.is_some(),
            draft: post.article.draft,
        }
    }
}
