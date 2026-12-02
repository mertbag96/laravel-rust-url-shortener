/**
 * Hand-written URLs (instead of Wayfinder) so these pages can be copied
 * unchanged into the Laravel Rust and Laravel Go versions of this app.
 */
export const routes = {
    index: (page = 1) => (page > 1 ? `/?page=${page}` : '/'),
    store: () => '/links',
    edit: (id: number) => `/links/${id}/edit`,
    update: (id: number) => `/links/${id}`,
    destroy: (id: number) => `/links/${id}`,
    stats: (id: number) => `/links/${id}/stats`,
};
