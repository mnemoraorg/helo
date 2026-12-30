# Postman API documentation

The native Postman resources in [`collections/-v1/`](collections/-v1/) document helo's public, versioned API contract and runnable request examples. Keep this resource tree synchronized with implemented HTTP endpoints rather than generating a separate collection.

Read the repository's [Postman authoring rules](../.devin/rules/api/postman.md) before adding or changing requests. The collection is automatically registered in Postman Local View by `.postman/resources.yaml`.

## Local environment

Use local services and disposable data only. Create or select a local Postman environment with this value:

| Variable   | Local value / purpose        |
| ---------- | ---------------------------- |
| `host-api` | `http://localhost:50080/api` |

Keep credentials, provider tokens, cookies, and customer data out of committed collection resources and saved examples. Files matching `postman/environments/*.environment.yaml` are intentionally gitignored; use them for machine-local values instead of committing secrets.

## Try the health request

1. Start the API with `bun dev` from the repository root, or `uv run uvicorn main:app --no-access-log --reload --port 50080` from `apps/api/`.
2. Select the local environment containing `host-api`.
3. Run **`/health`** in the `/v1` collection.
4. Expect a `200 OK` response matching the saved synthetic example:

   ```json
   { "status": "ok" }
   ```

## Validate local resources

```sh
postman collection lint postman/collections/-v1
postman workspace lint
```

Do not publish these resources to a cloud workspace or run them against non-local/production targets without explicit authorization.
