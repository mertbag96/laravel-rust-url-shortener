# URL Shortener — shared spec

This app is built three times with Inertia + React, once per Laravel flavor:

| App          | Repo                         |
| ------------ | ---------------------------- |
| Laravel PHP  | `laravel-php-url-shortener`  |
| Laravel Rust | `laravel-rust-url-shortener` |
| Laravel Go   | `laravel-go-url-shortener`   |

All three must behave identically: same routes, validation rules, Inertia page
names, prop shapes and database schema. The React pages are copied between repos
unchanged; only the backend differs. No authentication.

## Database (SQLite)

### `links`

| Column       | Type                        | Notes  |
| ------------ | --------------------------- | ------ |
| `id`         | integer, PK, auto-increment |        |
| `slug`       | string(32)                  | unique |
| `url`        | string(2048)                |        |
| `created_at` | timestamp                   | UTC    |
| `updated_at` | timestamp                   | UTC    |

### `clicks`

| Column          | Type                        | Notes                                                                       |
| --------------- | --------------------------- | --------------------------------------------------------------------------- |
| `id`            | integer, PK, auto-increment |                                                                             |
| `link_id`       | integer                     | FK → `links.id`, `ON DELETE CASCADE`                                        |
| `referrer_host` | string(255), nullable       | host of the `Referer` header, lowercased, `null` when missing or unparsable |
| `user_agent`    | string(512), nullable       | truncated to 512 characters                                                 |
| `created_at`    | timestamp                   | UTC                                                                         |

Index: `clicks (link_id, created_at)`.

## Routes

| Method   | Path                | Name             | Response                            |
| -------- | ------------------- | ---------------- | ----------------------------------- |
| `GET`    | `/`                 | `links.index`    | Inertia `links/index`               |
| `POST`   | `/links`            | `links.store`    | 302 → `/`, flash `success`          |
| `GET`    | `/links/{id}/edit`  | `links.edit`     | Inertia `links/edit`                |
| `PUT`    | `/links/{id}`       | `links.update`   | 303 → `/`, flash `success`          |
| `DELETE` | `/links/{id}`       | `links.destroy`  | 303 → `/`, flash `success`          |
| `GET`    | `/links/{id}/stats` | `links.stats`    | Inertia `links/stats`               |
| `GET`    | `/{slug}`           | `links.redirect` | 302 → `link.url`, records one click |

- Unknown `{id}` or `{slug}` → 404.
- `/{slug}` only matches `[a-z0-9-]{3,32}` and runs **without** sessions, cookies,
  CSRF or Inertia middleware (it is the hot path used for benchmarking).
- Validation failures redirect back with errors (standard Inertia behavior).

## Validation

| Field  | Store                                                                          | Update                                                     |
| ------ | ------------------------------------------------------------------------------ | ---------------------------------------------------------- |
| `url`  | required, string, max 2048, valid URL with `http` or `https` scheme            | same                                                       |
| `slug` | optional; when given: string, 3–32 chars, `^[a-z0-9-]+$`, not reserved, unique | **required**; same rules, unique ignoring the current link |

- Reserved slugs: `links`, `up`, `build`, `storage`.
- Slug input is trimmed and lowercased before validation.
- When `slug` is empty on store, generate a random 6-character slug from
  `[a-z0-9]`, retrying until it is unused.

## Flash messages

| Action  | Message               |
| ------- | --------------------- |
| store   | `Short link created.` |
| update  | `Short link updated.` |
| destroy | `Short link deleted.` |

Sent as Inertia flash data: `flash.success`.

## Inertia props

Timestamps are ISO 8601 strings in UTC (e.g. `2026-12-03T10:15:00.000000Z`).
`short_url` is `APP_URL` + `/` + `slug`.

```ts
type LinkItem = {
    id: number;
    slug: string;
    url: string;
    short_url: string;
    clicks_count: number;
    created_at: string;
};
```

### `links/index`

```ts
type IndexProps = {
    links: {
        data: LinkItem[]; // newest first (created_at desc, then id desc)
        current_page: number;
        last_page: number;
        per_page: number; // 10
        total: number;
    };
};
```

Page is read from `?page=N` (default 1).

### `links/edit`

```ts
type EditProps = {
    link: Pick<LinkItem, 'id' | 'slug' | 'url' | 'short_url'>;
};
```

### `links/stats`

```ts
type StatsProps = {
    link: LinkItem;
    // Last 7 days including today (UTC), oldest first, zero-filled.
    daily: { date: string; clicks: number }[]; // date is `YYYY-MM-DD`
    // Top 5 by clicks desc, then host asc (null first). `null` = direct.
    top_referrers: { host: string | null; clicks: number }[];
};
```

## Shared props

```ts
type SharedProps = {
    name: string; // APP_NAME
};
```
