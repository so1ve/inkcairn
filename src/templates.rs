mod article;
mod category;
mod feed;
mod layout;
mod listing;
mod search;

use std::cmp::Reverse;

use crate::categories::Category;
use crate::comments::CommentSnapshot;
use crate::content::CategoryPath;
use crate::metadata::Metadata;
use crate::render::{RenderedPage, RenderedPost};
use crate::url_path;

pub struct Build {
    pub label: String,
    pub url: Option<String>,
}

pub struct Snippets<'a> {
    pub head: Option<&'a str>,
    pub home: Option<&'a str>,
    pub after_content: Option<&'a str>,
}

pub struct Site<'a> {
    metadata: &'a Metadata,
    build: Option<Build>,
    pages: &'a [RenderedPage],
    comments: &'a CommentSnapshot,
    snippets: Snippets<'a>,
    root_url: String,
    generator: &'static str,
}

pub struct PageContext<'a, 'site> {
    site: &'a Site<'site>,
    title: String,
    description: Option<&'a str>,
    canonical_url: Option<String>,
    noindex: bool,
    navigation: Vec<Navigation<'a>>,
}

struct Navigation<'a> {
    href: String,
    label: &'a str,
    current: bool,
}

fn chronological_posts(posts: &[RenderedPost]) -> Vec<&RenderedPost> {
    let mut posts = posts.iter().collect::<Vec<_>>();
    posts.sort_by_key(|post| Reverse(post.article.published));
    posts
}

pub struct CategoryLink<'a> {
    pub href: String,
    pub label: &'a str,
}

pub struct CategoryTab<'a> {
    pub href: String,
    pub label: &'a str,
    pub post_count: usize,
    pub current: Option<&'static str>,
}

pub struct CategoryRow<'a> {
    pub is_sub: bool,
    pub items: Vec<CategoryTab<'a>>,
}

impl<'a> Site<'a> {
    pub fn new(
        metadata: &'a Metadata,
        build: Option<Build>,
        pages: &'a [RenderedPage],
        comments: &'a CommentSnapshot,
        snippets: Snippets<'a>,
    ) -> Self {
        let root_url = url_path::base(metadata.url.as_deref());

        Self {
            metadata,
            build,
            pages,
            comments,
            snippets,
            root_url,
            generator: crate::GENERATOR,
        }
    }

    fn href(&self, path: &str) -> String {
        format!("{}/{path}", self.root_url)
    }

    fn is_chinese(&self) -> bool {
        self.metadata
            .language
            .split('-')
            .next()
            .unwrap()
            .eq_ignore_ascii_case("zh")
    }

    fn label(&self, english: &'static str, chinese: &'static str) -> &'static str {
        if self.is_chinese() { chinese } else { english }
    }

    fn category_links<'path>(&self, path: &'path [CategoryPath]) -> Vec<CategoryLink<'path>> {
        path.iter()
            .map(|category| CategoryLink {
                href: self.href(&category.url),
                label: &category.label,
            })
            .collect()
    }

    fn category_rows<'c>(
        &self,
        all_categories: &'c [Category],
        active_path: &[CategoryPath],
        total_posts: usize,
    ) -> Vec<CategoryRow<'c>> {
        if all_categories.is_empty() {
            return Vec::new();
        }

        let mut rows = Vec::new();
        let mut top_items = Vec::with_capacity(all_categories.len() + 1);
        top_items.push(CategoryTab {
            href: self.href("posts.html"),
            label: self.label("All", "全部"),
            post_count: total_posts,
            current: active_path.is_empty().then_some("page"),
        });
        for category in all_categories {
            let head = category.path.last().unwrap();
            let current = match active_path.first() {
                Some(first) if first.url == head.url && active_path.len() == 1 => Some("page"),
                Some(first) if first.url == head.url => Some("true"),
                _ => None,
            };
            top_items.push(CategoryTab {
                href: self.href(&head.url),
                label: &head.label,
                post_count: category.post_count(),
                current,
            });
        }
        rows.push(CategoryRow {
            is_sub: false,
            items: top_items,
        });

        let mut level = all_categories;
        for depth in 0..active_path.len() {
            let target = &active_path[depth];
            let Some(node) = level
                .iter()
                .find(|category| category.path.last().is_some_and(|p| p.url == target.url))
            else {
                break;
            };
            if node.children.is_empty() {
                break;
            }

            let items = node
                .children
                .iter()
                .map(|child| {
                    let current_seg = child.path.last().unwrap();
                    let current = match active_path.get(depth + 1) {
                        Some(next)
                            if next.url == current_seg.url && active_path.len() == depth + 2 =>
                        {
                            Some("page")
                        }
                        Some(next) if next.url == current_seg.url => Some("true"),
                        _ => None,
                    };
                    CategoryTab {
                        href: self.href(&current_seg.url),
                        label: &current_seg.label,
                        post_count: child.post_count(),
                        current,
                    }
                })
                .collect();

            rows.push(CategoryRow {
                is_sub: true,
                items,
            });
            level = &node.children;
        }

        rows
    }
}
