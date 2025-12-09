# Webhook Multiplexer

A Rust-based webhook multiplexer that receives webhooks from Overseerr (or any webhook source) and fans them out to multiple Home Assistant instances or other targets. Features a modern web GUI for easy target management.

## Features

- 🔀 **Fan-out forwarding**: Receive one webhook, forward to multiple targets
- 🎯 **Concurrent delivery**: All targets receive webhooks simultaneously
- 🌐 **Web GUI**: Modern, dark-themed interface for managing targets
- ⚡ **Fast & lightweight**: Built with Rust for performance
- 🐳 **Docker ready**: Includes Dockerfile and docker-compose.yml
- 🔧 **Environment config**: Optional pre-configuration via environment variables

## Project Structure

```
webhook-multiplexer/
├── Cargo.toml              # Rust dependencies
├── Dockerfile              # Multi-stage Docker build
├── docker-compose.yml      # Docker Compose configuration
├── src/
│   ├── main.rs            # Application entry point and router
│   ├── handlers.rs        # HTTP endpoint handlers
│   └── state.rs           # Application state and data structures
└── static/
    └── index.html         # Web GUI (HTML/CSS/JS)
```

## Quick Start

### Using Docker Compose (Recommended)

1. **Build and start the service:**
   ```bash
   docker-compose up -d
   ```

2. **Access the web GUI:**
   Open http://localhost:8080 in your browser

3. **Add webhook targets:**
   - Enter a name (e.g., "Home Assistant 1")
   - Enter the webhook URL (e.g., http://homeassistant.local:8123/api/webhook/...)
   - Click "Add Target"

4. **Configure Overseerr:**
   - In Overseerr, go to Settings → Notifications → Webhook
   - Set webhook URL to: `http://your-server:8080/webhook`
   - Configure the events you want to forward

### Using Cargo (Development)

1. **Run the application:**
   ```bash
   cargo run
   ```

2. **Access at http://localhost:8080**

## Testing

### 1. Test the webhook endpoint

Send a test POST request:

```bash
curl -X POST http://localhost:8080/webhook \
  -H "Content-Type: application/json" \
  -d '{"test": "data", "event": "test"}'
```

### 2. Check the logs

View container logs to see forwarding activity:

```bash
docker-compose logs -f
```

You should see output like:
```
Received webhook, body length: 28 bytes
Forwarding to 2 enabled target(s)
✓ Forwarded to Home Assistant 1 (http://ha1.local/webhook): 200 OK
✓ Forwarded to Home Assistant 2 (http://ha2.local/webhook): 200 OK
```

### 3. Test with webhook.site

For testing without actual Home Assistant:

1. Go to https://webhook.site
2. Copy your unique webhook URL
3. Add it as a target in the web GUI
4. Send a test webhook to http://localhost:8080/webhook
5. Check webhook.site to see the forwarded request

## API Endpoints

### Webhook Endpoint
- **POST /webhook** - Receive and forward webhook to all enabled targets
  - Accepts any body content
  - Returns 200 OK immediately
  - Forwards asynchronously to all enabled targets

### Management API
- **GET /api/targets** - Get all webhook targets (JSON)
- **POST /api/targets/add** - Add new target
  - Form params: `name`, `url`
- **POST /api/targets/update** - Update existing target
  - Form params: `id`, `name`, `url`, `enabled`
- **POST /api/targets/delete** - Delete target
  - Form params: `id`

### Health Check
- **GET /health** - Returns 200 OK if service is running

## Environment Variables

| Variable | Description | Default |
|----------|-------------|---------|
| `PORT` | HTTP server port | `8080` |
| `WEBHOOK_TARGETS` | Pre-configure targets (JSON array) | None |

### Pre-configuring Targets

You can pre-configure webhook targets via the `WEBHOOK_TARGETS` environment variable:

```yaml
# docker-compose.yml
environment:
  - WEBHOOK_TARGETS=[{"name":"Home1","url":"http://ha1.local/webhook"},{"name":"Home2","url":"http://ha2.local/webhook"}]
```

Or using Docker run:

```bash
docker run -p 8080:8080 \
  -e WEBHOOK_TARGETS='[{"name":"Home1","url":"http://ha1.local/webhook"}]' \
  webhook-multiplexer
```

## Web GUI Features

- **Dark theme**: Easy on the eyes for late-night configuration
- **Toggle targets**: Enable/disable targets without deleting them
- **Copy webhook URL**: One-click copy to clipboard
- **Real-time updates**: Changes take effect immediately
- **Confirmation dialogs**: Prevents accidental deletions

## Architecture

### Concurrency Model
- Uses Tokio async runtime for high-performance I/O
- Webhook forwarding happens in parallel using `tokio::spawn`
- State is protected with `Arc<RwLock<>>` for thread-safe access

### Request Flow
1. Incoming webhook received at `/webhook`
2. Body and headers extracted
3. All enabled targets retrieved from state
4. For each target, spawn async task to forward webhook
5. Return 200 OK immediately (don't wait for forwards)
6. Each forward task sends HTTP POST with original body/headers
7. Log success/failure for each target

### Error Handling
- Individual forward failures don't affect other targets
- Errors are logged but don't crash the service
- Invalid UUID formats return 400 Bad Request
- Missing targets return 404 Not Found

## Building for Production

### Multi-stage Docker Build
The Dockerfile uses a multi-stage build for minimal image size:
- Stage 1: Compile Rust application with Alpine + musl
- Stage 2: Runtime image with just the binary and static files
- Final image size: ~15MB (compared to ~1GB with full Rust toolchain)

### Build the image:
```bash
docker build -t webhook-multiplexer .
```

### Run the container:
```bash
docker run -p 8080:8080 webhook-multiplexer
```

## Troubleshooting

### Webhooks not being forwarded
- Check target URLs are correct and reachable
- Verify targets are enabled (toggle switch is green)
- Check container logs for error messages

### Can't access web GUI
- Ensure port 8080 is not in use by another service
- Check firewall settings
- Try accessing via http://localhost:8080 (not https)

### Docker build fails
- Ensure you have Docker installed and running
- Try: `docker-compose build --no-cache`

## License

MIT

## Contributing

Contributions welcome! Please open an issue or submit a pull request.
