# Aptly Gateway - Design Document

## Overview

A Rust API server that accepts authenticated `.deb` uploads from CI, drives aptly's REST API to import, snapshot, and
publish packages to S3. The gateway is the only write path to aptly. Downloads are served directly from the CDN
(published by aptly internally).

```
CI Job --POST /api/v1/publish (Bearer + multipart: metadata JSON + .deb files)-> Gateway -> aptly API -> S3/CDN (Uploaded)
```

## Architecture

Three components, each in its own container:

- **Gateway**: Rust service, publicly exposed behind TLS termination.
- **aptly**: Runs `aptly api serve` on a local port, no auth, not publicly exposed.
- **S3**: S3-compatible, serves the published repo to apt clients via a CDN pull zone.

## Distribution Model

One aptly local repo per distribution (e.g., `repo-trixie`, `repo-bookworm`). The same `.deb` can be imported into
multiple repos. aptly's pool deduplicates by file hash - identical `.deb` files imported into multiple repos occupy one
storage object on S3. The gateway is configured with a list of allowed distributions. CI specifies target distributions
per upload. If absent, default to all configured distributions.

## Gateway API

### POST /api/v1/publish

- **Headers**: `Authorization: Bearer <key>`, `X-Distribution: <name>` (scope check against key's glob).
- **Body**: `multipart/form-data` with:
    - One `metadata` part (JSON): `{"distributions": ["trixie", "bookworm"]}`. If omitted, default to all configured
      distributions.
    - One or more `file` parts: each a `.deb` package. Multiple files (including dependencies) can be uploaded in the
      same request.
- **Returns**: 200 with publish result (files, versions uploaded, distributions published), or error.

### Streaming Design

Files stream directly to aptly without buffering the whole file in memory.

- The JSON metadata part is small - buffer and parse it.
- Each file part streams chunk-by-chunk to aptly via
  `reqwest::multipart::Part::stream(reqwest::Body::wrap_stream(...))`.
- multer's `Field` is not `'static` (borrows from `Multipart`), but `reqwest::Body::wrap_stream` requires `'static`.
  Bridge this with `async_stream::stream!` or a `tokio_util::io::ReaderStream` adapter that owns the field.
- Memory footprint during upload is one chunk at a time, regardless of file size.

### Request Flow

1. Generate a UUID for the aptly upload directory (`:uploadDir`).
2. Parse multipart fields:
    - `metadata` part -> buffer, parse distributions.
    - `file` parts -> stream each to aptly's `POST /api/files/:uploadDir` (one multipart request, all files in the same
      staging directory).
3. For each target distribution: `POST /api/repos/repo-:dist/file/:uploadDir?forceReplace=1` (imports all files from the
   staging directory).
4. Continue with retention, snapshot, publish (below).
5. Clean up: `DELETE /api/files/:uploadDir`.

## Pipeline (Per Upload, Synchronous)

For each target distribution, the gateway executes the following sequence against aptly's REST API. All calls are
synchronous.

### 1. Upload to aptly Staging

```
POST /api/files/:uploadDir
```

`:uploadDir` is a unique per-request identifier. Files land in aptly's staging area, not yet in any repo.

### 2. Import Into Local Repo

```
POST /api/repos/repo-:dist/file/:uploadDir?forceReplace=1
```

aptly parses the `.deb`, adds it to the local repo, and deletes the staging file. Adding the same package (name +
version) is idempotent - not an error.

### 3. Retention (Package Versions)

Query all packages in the repo, group by package name, sort by Debian version comparison, and remove versions beyond N
and N-1:

```
DELETE /api/repos/repo-:dist/packages
Body: {"PackageRefs": ["<package keys for old versions>"]}
```

This requires Debian version comparison, not lexical sort. Versions use epochs, tildes, and revision rules per
`deb-version(5)`.

### 4. Create Snapshot

```
POST /api/repos/repo-:dist/snapshots
Body: {"Name": "snap-<dist>-<timestamp>", "Description": "Auto-snapshot"}
```

A snapshot is immutable and captures the repo state at this moment.

### 5. Publish or Switch

First, query existing publishes to determine whether to create or switch:

```
GET /api/publish
```

If a publish exists for this distribution on the S3 endpoint, switch to the new snapshot:

```
PUT /api/publish/s3:ceph:/trixie
Body: {"Snapshots": [{"Component": "main", "Name": "snap-<dist>-<timestamp>"}]}
```

If no publish exists, create one:

```
POST /api/publish/s3:ceph:
Body: {
  "SourceKind": "snapshot",
  "Sources": [{"Component": "main", "Name": "snap-<dist>-<timestamp>"}],
  "Distribution": "trixie",
  "Architectures": ["amd64"]
}
```

aptly signs the Release and InRelease files with GPG (configured in the aptly container), uploads changed files to S3,
and cleans up unreferenced S3 objects.

### 6. Snapshot Retention

Keep the currently-published snapshot and the previous one. Drop older snapshots:

```
DELETE /api/snapshots/:name?force=1
```

A snapshot that is currently published cannot be deleted.

## First-Run Bootstrap

On startup, the gateway checks whether each configured distribution's local repo exists:

```
GET /api/repos/repo-:dist
```

If 404, create it:

```
POST /api/repos
Body: {"Name": "repo-:dist", "DefaultDistribution": ":dist", "DefaultComponent": "main"}
```

## Configuration

The gateway reads a TOML config file. Changing distributions or API keys is a config redeploy, not a code change.

```toml
[aptly]
api_url = "http://aptly:8080"
s3_endpoint = "ceph"          # matches S3PublishEndpoints name in aptly.conf
component = "main"
architectures = ["amd64"]
[distributions]
allowed = ["trixie"]
default = "trixie"            # used when CI omits dist param
[retention]
package_versions = 2          # keep N and N-1
snapshots = 2                 # keep current + previous
[auth]
api_keys = [
    { key = "ci-key-abc123", name = "github-actions" },
    { key = "local-key-def456", name = "home-laptop" }
]
```

## aptly.conf (aptly Container, Static)

The S3 endpoint for ceph requires specific settings due to its S3 compatibility limitations:

```json
{
  "S3PublishEndpoints": {
    "ceph": {
      "region": "",
      "bucket": "your-storage-zone-name",
      "endpoint": "example.com",
      "awsAccessKeyID": "blah",
      "awsSecretAccessKey": "blah",
      "acl": "",
      "disableMultiDel": true
    }
  }
}
```

## Concurrency

All pipeline operations are serialized as needed. Uploads can be concurrent, but some operations like publishing to S3
should be behind a lock.

Ideally, requests are coalesced.

Need to confirm what aptly's actual concurrency model is.
