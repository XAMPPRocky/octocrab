//! Using GitHub's search.

use crate::{models, Octocrab};

/// Handler for the search API.
///
/// Created with [`Octocrab::search`].
pub struct SearchHandler<'octo> {
    crab: &'octo Octocrab,
}

impl<'octo> SearchHandler<'octo> {
    pub(crate) fn new(crab: &'octo Octocrab) -> Self {
        Self { crab }
    }

    /// Searches for all the repositories matching the search query.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/search/search#search-repositories)
    ///
    /// ```no_run
    ///# async fn run() -> octocrab::Result<()> {
    /// let page = octocrab::instance()
    ///     .search()
    ///     .repositories("tetris language:rust")
    ///     .sort("stars")
    ///     .order("desc")
    ///     .send()
    ///     .await?;
    ///# Ok(())
    ///# }
    /// ```
    pub fn repositories<'query>(
        self,
        query: &'query (impl AsRef<str> + ?Sized),
    ) -> QueryHandler<'octo, 'query, models::Repository> {
        QueryHandler::new(self.crab, "repositories", query.as_ref())
    }

    /// Searches for all the commits matching the search query.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/search/search#search-commits)
    ///
    /// ```no_run
    ///# async fn run() -> octocrab::Result<()> {
    /// let page = octocrab::instance()
    ///     .search()
    ///     .commits("hello world repo:XAMPPRocky/octocrab")
    ///     .sort("author-date")
    ///     .order("desc")
    ///     .send()
    ///     .await?;
    ///# Ok(())
    ///# }
    /// ```
    pub fn commits<'query>(
        self,
        query: &'query (impl AsRef<str> + ?Sized),
    ) -> QueryHandler<'octo, 'query, models::search::CommitSearchResultItem> {
        QueryHandler::new(self.crab, "commits", query.as_ref())
    }

    /// Searches for all users matching the search query.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/search/search#search-users)
    ///
    /// ```no_run
    ///# async fn run() -> octocrab::Result<()> {
    /// let page = octocrab::instance()
    ///     .search()
    ///     .users("bors type:user")
    ///     .sort("followers")
    ///     .order("desc")
    ///     .send()
    ///     .await?;
    ///# Ok(())
    ///# }
    /// ```
    pub fn users<'query>(
        self,
        query: &'query (impl AsRef<str> + ?Sized),
    ) -> QueryHandler<'octo, 'query, models::Author> {
        QueryHandler::new(self.crab, "users", query.as_ref())
    }

    /// Searches for all the issues matching the search query.
    /// ```no_run
    ///# async fn run() -> octocrab::Result<()> {
    /// let page = octocrab::instance()
    ///     .search()
    ///     .issues_and_pull_requests("GitHub Octocrab in:readme user:ferris")
    ///     .sort("comments")
    ///     .order("asc")
    ///     .send()
    ///     .await?;
    ///# Ok(())
    ///# }
    /// ```
    pub fn issues_and_pull_requests<'query>(
        self,
        query: &'query (impl AsRef<str> + ?Sized),
    ) -> QueryHandler<'octo, 'query, models::issues::Issue> {
        QueryHandler::new(self.crab, "issues", query.as_ref())
    }

    /// Searches for all code matching the search query.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/search/search#search-code)
    ///
    /// ```no_run
    ///# async fn run() -> octocrab::Result<()> {
    /// let page = octocrab::instance()
    ///     .search()
    ///     .code("println! language:rust repo:rust-lang/rust")
    ///     .sort("indexed")
    ///     .order("asc")
    ///     .send()
    ///     .await?;
    ///# Ok(())
    ///# }
    /// ```
    pub fn code<'query>(
        self,
        query: &'query (impl AsRef<str> + ?Sized),
    ) -> QueryHandler<'octo, 'query, models::Code> {
        QueryHandler::new(self.crab, "code", query.as_ref())
    }

    /// Searches for all the issues matching the search query.
    ///
    /// Alias for [`SearchHandler::issues_and_pull_requests`].
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/search/search?apiVersion=2022-11-28#search-issues-and-pull-requests)
    ///
    /// ```no_run
    ///# async fn run() -> octocrab::Result<()> {
    /// let page = octocrab::instance()
    ///     .search()
    ///     .issues("GitHub Octocrab in:readme user:ferris")
    ///     .sort("comments")
    ///     .order("asc")
    ///     .send()
    ///     .await?;
    ///# Ok(())
    ///# }
    /// ```
    pub fn issues<'query>(
        self,
        query: &'query (impl AsRef<str> + ?Sized),
    ) -> QueryHandler<'octo, 'query, models::issues::Issue> {
        self.issues_and_pull_requests(query)
    }

    /// Searches for all labels in a repository matching the search query.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/search/search?apiVersion=2022-11-28#search-labels)
    ///
    /// ```no_run
    ///# async fn run() -> octocrab::Result<()> {
    /// let page = octocrab::instance()
    ///     .search()
    ///     .labels(260152030, "bug")
    ///     .sort("created")
    ///     .order("desc")
    ///     .send()
    ///     .await?;
    ///# Ok(())
    ///# }
    /// ```
    pub fn labels<'query>(
        self,
        repository_id: impl Into<models::RepositoryId>,
        query: &'query (impl AsRef<str> + ?Sized),
    ) -> QueryHandler<'octo, 'query, models::search::LabelSearchResultItem> {
        let mut handler = QueryHandler::new(self.crab, "labels", query.as_ref());
        handler.repository_id = Some(repository_id.into());
        handler
    }

    /// Searches for all topics matching the search query.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/search/search?apiVersion=2022-11-28#search-topics)
    ///
    /// ```no_run
    ///# async fn run() -> octocrab::Result<()> {
    /// let page = octocrab::instance()
    ///     .search()
    ///     .topics("rust")
    ///     .per_page(10)
    ///     .send()
    ///     .await?;
    ///# Ok(())
    ///# }
    /// ```
    pub fn topics<'query>(
        self,
        query: &'query (impl AsRef<str> + ?Sized),
    ) -> QueryHandler<'octo, 'query, models::search::TopicSearchResultItem> {
        QueryHandler::new(self.crab, "topics", query.as_ref())
    }
}

/// A handler for handling search queries to GitHub.
#[derive(Clone, Debug, serde::Serialize)]
pub struct QueryHandler<'octo, 'query, T> {
    #[serde(skip)]
    return_type: std::marker::PhantomData<T>,
    #[serde(skip)]
    crab: &'octo Octocrab,
    #[serde(skip)]
    route: &'static str,
    #[serde(rename = "q")]
    query: &'query str,
    #[serde(skip_serializing_if = "Option::is_none")]
    repository_id: Option<models::RepositoryId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    per_page: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    page: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sort: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    order: Option<String>,
    #[serde(skip)]
    text_match: bool,
}

impl<'octo, 'query, T> QueryHandler<'octo, 'query, T> {
    pub(crate) fn new(crab: &'octo Octocrab, route: &'static str, query: &'query str) -> Self {
        Self {
            crab,
            order: None,
            page: None,
            per_page: None,
            query,
            repository_id: None,
            return_type: std::marker::PhantomData,
            route,
            sort: None,
            text_match: false,
        }
    }

    /// Sets the `repository_id` parameter for the query (required for searching labels).
    pub fn repository_id(mut self, repository_id: impl Into<models::RepositoryId>) -> Self {
        self.repository_id = Some(repository_id.into());
        self
    }

    /// Sets the `sort` parameter for the query. The exact parameters for this
    /// method will vary based on what is being searched.
    pub fn sort<S: Into<String>>(mut self, sort: impl Into<Option<S>>) -> Self {
        self.sort = sort.into().map(S::into);
        self
    }

    /// Sets the `order` parameter for the query. The exact parameters for this
    /// method will vary based on what is being searched.
    pub fn order<S: Into<String>>(mut self, order: impl Into<Option<S>>) -> Self {
        self.order = order.into().map(S::into);
        self
    }

    /// Results per page (max 100).
    pub fn per_page(mut self, per_page: impl Into<u8>) -> Self {
        self.per_page = Some(per_page.into());
        self
    }

    /// Page number of the results to fetch.
    pub fn page(mut self, page: impl Into<u32>) -> Self {
        self.page = Some(page.into());
        self
    }

    /// Requests text-match metadata in the search response by sending
    /// `Accept: application/vnd.github.text-match+json`.
    ///
    /// When enabled, matching search items populate their `text_matches` field
    /// (for example on [`models::Repository`], [`models::Code`],
    /// [`models::Author`], [`models::issues::Issue`],
    /// [`models::search::CommitSearchResultItem`],
    /// [`models::search::LabelSearchResultItem`], and
    /// [`models::search::TopicSearchResultItem`]).
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/search/search#text-match-metadata)
    ///
    /// ```no_run
    ///# async fn run() -> octocrab::Result<()> {
    /// let page = octocrab::instance()
    ///     .search()
    ///     .repositories("tetris language:rust")
    ///     .text_match(true)
    ///     .send()
    ///     .await?;
    ///# Ok(())
    ///# }
    /// ```
    pub fn text_match(mut self, enabled: bool) -> Self {
        self.text_match = enabled;
        self
    }

    /// Overrides the deserialized item type `U` for the search results while
    /// preserving all query parameters and options.
    ///
    /// ```no_run
    ///# async fn run() -> octocrab::Result<()> {
    /// #[derive(serde::Deserialize)]
    /// struct MinimalRepo {
    ///     full_name: String,
    /// }
    ///
    /// let page = octocrab::instance()
    ///     .search()
    ///     .repositories("tetris language:rust")
    ///     .with_result_type::<MinimalRepo>()
    ///     .send()
    ///     .await?;
    ///# Ok(())
    ///# }
    /// ```
    pub fn with_result_type<U>(self) -> QueryHandler<'octo, 'query, U> {
        QueryHandler {
            return_type: std::marker::PhantomData,
            crab: self.crab,
            route: self.route,
            query: self.query,
            repository_id: self.repository_id,
            per_page: self.per_page,
            page: self.page,
            sort: self.sort,
            order: self.order,
            text_match: self.text_match,
        }
    }
}

impl<T: serde::de::DeserializeOwned> QueryHandler<'_, '_, T> {
    /// Send the actual request.
    pub async fn send(self) -> crate::Result<crate::Page<T>> {
        let route = format!("/search/{}", self.route);
        if self.text_match {
            let mut headers = http::header::HeaderMap::with_capacity(1);
            headers.insert(
                http::header::ACCEPT,
                http::header::HeaderValue::from_static("application/vnd.github.text-match+json"),
            );
            self.crab
                .get_with_headers(route, Some(&self), Some(headers))
                .await
        } else {
            self.crab.get(route, Some(&self)).await
        }
    }
}
