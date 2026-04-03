# LAN Share - 局域网文件共享工具

一个简单的局域网文本共享工具，参考 X (Twitter) 风格设计。支持在同一局域网内的设备间快速分享文本内容。

## 功能

- 📝 文本消息分享（类似 Tweet）
- 📋 一键复制内容
- 🗑️ 删除单条消息或清空全部
- 🔄 自动刷新（每10秒）
- 📱 响应式设计，支持移动端
- 🎨 暗黑主题，X风格界面

## 技术栈

- **后端**: Rust + Axum + SQLite
- **前端**: 原生 HTML/CSS/JS

## 数据库初始化

本项目使用 SQLite 数据库，**无需手动执行迁移脚本**。程序启动时会自动完成以下初始化：

### 自动初始化

```rust
// 程序启动时自动执行
1. 连接 SQLite 数据库（如果不存在则自动创建）
2. 创建 messages 表（CREATE TABLE IF NOT EXISTS）
   - id: TEXT PRIMARY KEY
   - content: TEXT NOT NULL
   - created_at: DATETIME DEFAULT CURRENT_TIMESTAMP
```

### 配置数据库路径

默认使用当前目录下的 `share.db` 文件，可通过环境变量自定义：

```bash
# Linux/macOS
export DATABASE_URL="sqlite:/path/to/your/share.db"
cargo run

# Windows PowerShell
$env:DATABASE_URL="sqlite:C:\path\to\your\share.db"
cargo run
```

### 重置数据库

如需清空数据重新开始，直接删除数据库文件即可：

```bash
# 停止程序后执行
rm share.db

# 下次启动时自动重新创建
```

## 快速开始

### 安装依赖

需要安装 Rust 和 SQLx CLI：

```bash
# 安装 Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 安装 SQLx CLI
cargo install sqlx-cli --no-default-features --features native-tls,sqlite
```

### 运行

```bash
# 克隆或下载项目
cd lan-share

# 运行（开发模式）
cargo run

# 或构建并运行（发布模式）
cargo build --release
./target/release/lan-share
```

服务器启动后，访问 `http://localhost:3000`

## 局域网访问

1. 查看本机 IP 地址：
   - macOS/Linux: `ifconfig` 或 `ip addr`
   - Windows: `ipconfig`

2. 在其他设备上访问：
   ```
   http://<你的IP地址>:3000
   ```

3. 确保防火墙允许 3000 端口访问

## API 接口

| 方法 | 路径 | 描述 |
|------|------|------|
| GET | `/api/messages` | 获取所有消息 |
| POST | `/api/messages` | 创建新消息 |
| DELETE | `/api/messages/:id` | 删除指定消息 |
| DELETE | `/api/messages` | 清空所有消息 |

## 项目结构

```
lan-share/
├── Cargo.toml          # Rust 依赖
├── src/
│   ├── main.rs        # 服务器入口
│   ├── db.rs          # 数据库操作
│   ├── handlers.rs    # HTTP 处理器
│   └── models.rs      # 数据模型
├── static/
│   └── index.html     # 前端页面
└── README.md
```

## 截图

![预览](screenshot.png)

## 许可证

MIT License - 仅供个人使用