# rsnt

一个轻量级、高性能的 ntfy 兼容通知服务器，使用 Rust + Axum 构建。

**100% Pure VibeCoding**
> 除了这句话都是AI写的

## 功能特点

- ✅ **ntfy 兼容 API** - 支持现有的 ntfy CLI、手机 App 和 Web UI
- ✅ **发布消息** - POST 请求发布文本消息，支持 Title 和 Priority 头
- ✅ **SSE 订阅** - 实时服务器推送事件
- ✅ **JSON 流** - 换行分隔的 JSON 流格式
- ✅ **RAW 流** - 纯文本流格式
- ✅ **多主题订阅** - 支持逗号分隔的多主题订阅
- ✅ **WebUI** - 内置现代化 Web 界面
- ✅ **CORS 支持** - 完全放行跨域请求
- ⚡ **高性能** - 使用 Tokio 异步运行时和 DashMap 并发状态管理

## 技术栈

- **Web 框架**: Axum 0.7
- **异步运行时**: Tokio
- **并发状态管理**: DashMap
- **Pub/Sub**: Tokio Broadcast Channel
- **JSON 序列化**: Serde + Serde_json
- **CORS**: Tower-http

## 快速开始

### 安装

```bash
# 克隆项目
git clone https://github.com/your-username/rsnt.git
cd rsnt

# 编译项目
cargo build --release

# 运行服务器
cargo run --release
```

### 使用预构建二进制

```bash
# 下载预构建二进制（待添加）
# 运行
./rsnt
```

服务器将在 `http://0.0.0.0:8080` 启动。

## API 使用

### 发布消息

```bash
# 基本发布
curl -d "Hello from rsnt!" http://localhost:8080/mytopic

# 带标题和优先级
curl -d "Urgent message" \
  -H "Title: Important Alert" \
  -H "Priority: 5" \
  http://localhost:8080/mytopic
```

**响应格式：**
```json
{
  "id": "random-uuid",
  "time": 1671441853,
  "event": "message",
  "topic": "mytopic",
  "message": "Hello from rsnt!",
  "title": "Important Alert",
  "priority": 5
}
```

### 订阅消息

**SSE 订阅（推荐）：**
```bash
curl http://localhost:8080/mytopic/sse
```

**JSON 流订阅：**
```bash
curl http://localhost:8080/mytopic/json
```

**RAW 流订阅：**
```bash
curl http://localhost:8080/mytopic/raw
```

### 多主题订阅

```bash
curl http://localhost:8080/topic1,topic2,topic3/sse
```

## WebUI

访问 `http://localhost:8080` 即可使用内置的 Web 界面：

- **发布消息** - 填写主题、标题、优先级和消息内容
- **订阅消息** - 输入主题名称进行实时订阅
- **连接状态** - 实时显示连接状态
- **消息列表** - 按时间倒序显示收到的消息

## API 参考

### POST /:topic

发布消息到指定主题。

**请求头：**
- `Title` (可选): 消息标题
- `Priority` (可选): 优先级 1-5，默认 3

**请求体：**
- 纯文本消息内容

**响应：**
- JSON 格式的消息对象

### GET /:topic/sse

订阅主题的 SSE 流。

**响应：**
- `Content-Type: text/event-stream`
- SSE 格式的实时消息流

### GET /:topic/json

订阅主题的 JSON 流（NDJSON 格式）。

**响应：**
- `Content-Type: application/json`
- 每行一个 JSON 对象

### GET /:topic/raw

订阅主题的纯文本流。

**响应：**
- `Content-Type: text/plain`
- 每行一条消息

## 项目结构

```
rsnt/
├── src/
│   ├── main.rs      # 主函数和路由配置
│   ├── handlers.rs  # HTTP 请求处理器
│   ├── types.rs     # 类型定义（NtfyMessage, AppState）
│   └── webui.rs     # WebUI HTML 页面
├── Cargo.toml       # 依赖配置
├── Cargo.lock       # 依赖锁定
└── README.md        # 项目文档
```

## 与 ntfy 兼容性

rsnt 实现了 ntfy 的核心 HTTP API 契约，确保与现有 ntfy 客户端无缝兼容：

- ✅ ntfy CLI (`ntfy publish`, `ntfy subscribe`)
- ✅ ntfy 手机 App（Android/iOS）
- ✅ ntfy Web UI
- ✅ 第三方客户端

## 配置

目前 rsnt 使用默认配置：
- 监听地址: `0.0.0.0:8080`
- Broadcast 缓冲区: 100 条消息
- CORS: 全部放行

未来版本将支持配置文件。

## 许可证

MIT License

## 贡献

欢迎提交 Issue 和 Pull Request！

## 开发

```bash
# 开发模式运行
cargo run

# 运行测试（待添加）
cargo test

# 构建发布版本
cargo build --release
```