use axum::response::IntoResponse;

pub async fn serve_webui() -> impl IntoResponse {
    let html = r#"
<!DOCTYPE html>
<html lang="zh-CN">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>rsnt - ntfy-compatible notification server</title>
    <style>
        * {
            margin: 0;
            padding: 0;
            box-sizing: border-box;
        }
        
        body {
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, sans-serif;
            background: linear-gradient(135deg, #1a1a2e 0%, #16213e 100%);
            min-height: 100vh;
            color: #fff;
        }
        
        .container {
            max-width: 800px;
            margin: 0 auto;
            padding: 20px;
        }
        
        .header {
            text-align: center;
            margin-bottom: 30px;
            padding: 20px 0;
        }
        
        .header h1 {
            font-size: 2.5rem;
            background: linear-gradient(90deg, #4facfe, #00f2fe);
            -webkit-background-clip: text;
            -webkit-text-fill-color: transparent;
            background-clip: text;
        }
        
        .header p {
            color: #aaa;
            margin-top: 10px;
        }
        
        .card {
            background: rgba(255, 255, 255, 0.05);
            backdrop-filter: blur(10px);
            border-radius: 12px;
            padding: 20px;
            margin-bottom: 20px;
            border: 1px solid rgba(255, 255, 255, 0.1);
        }
        
        .card-header {
            font-size: 1.2rem;
            font-weight: 600;
            margin-bottom: 15px;
            display: flex;
            align-items: center;
            gap: 10px;
        }
        
        .card-header::before {
            content: '';
            width: 4px;
            height: 20px;
            background: linear-gradient(180deg, #4facfe, #00f2fe);
            border-radius: 2px;
        }
        
        .form-group {
            margin-bottom: 15px;
        }
        
        .form-group label {
            display: block;
            margin-bottom: 5px;
            color: #ccc;
            font-size: 0.9rem;
        }
        
        .form-group input,
        .form-group textarea,
        .form-group select {
            width: 100%;
            padding: 12px;
            background: rgba(255, 255, 255, 0.05);
            border: 1px solid rgba(255, 255, 255, 0.1);
            border-radius: 8px;
            color: #fff;
            font-size: 1rem;
            transition: all 0.3s ease;
        }
        
        .form-group input:focus,
        .form-group textarea:focus,
        .form-group select:focus {
            outline: none;
            border-color: #4facfe;
            box-shadow: 0 0 0 3px rgba(79, 172, 254, 0.2);
        }
        
        .form-group textarea {
            resize: vertical;
            min-height: 80px;
        }
        
        .btn {
            padding: 12px 30px;
            border: none;
            border-radius: 8px;
            font-size: 1rem;
            font-weight: 600;
            cursor: pointer;
            transition: all 0.3s ease;
        }
        
        .btn-primary {
            background: linear-gradient(135deg, #4facfe, #00f2fe);
            color: #000;
        }
        
        .btn-primary:hover {
            transform: translateY(-2px);
            box-shadow: 0 5px 20px rgba(79, 172, 254, 0.4);
        }
        
        .btn-success {
            background: linear-gradient(135deg, #11998e, #38ef7d);
            color: #000;
        }
        
        .btn-danger {
            background: linear-gradient(135deg, #eb3349, #f45c43);
            color: #fff;
        }
        
        .btn-group {
            display: flex;
            gap: 10px;
            flex-wrap: wrap;
        }
        
        .message-list {
            max-height: 400px;
            overflow-y: auto;
        }
        
        .message {
            background: rgba(255, 255, 255, 0.05);
            border-radius: 8px;
            padding: 15px;
            margin-bottom: 10px;
            border-left: 4px solid #4facfe;
            transition: all 0.3s ease;
        }
        
        .message:hover {
            background: rgba(255, 255, 255, 0.08);
        }
        
        .message-header {
            display: flex;
            justify-content: space-between;
            align-items: center;
            margin-bottom: 8px;
        }
        
        .message-title {
            font-weight: 600;
            color: #4facfe;
        }
        
        .message-time {
            font-size: 0.8rem;
            color: #666;
        }
        
        .message-priority {
            font-size: 0.7rem;
            padding: 2px 8px;
            border-radius: 10px;
            background: rgba(255, 255, 255, 0.1);
        }
        
        .message-content {
            color: #ddd;
            line-height: 1.5;
        }
        
        .message-topic {
            font-size: 0.8rem;
            color: #888;
            margin-top: 8px;
        }
        
        .status {
            display: inline-flex;
            align-items: center;
            gap: 8px;
            padding: 8px 15px;
            border-radius: 20px;
            font-size: 0.9rem;
        }
        
        .status.connected {
            background: rgba(56, 239, 125, 0.2);
            color: #38ef7d;
        }
        
        .status.disconnected {
            background: rgba(235, 51, 73, 0.2);
            color: #eb3349;
        }
        
        .status::before {
            content: '';
            width: 8px;
            height: 8px;
            border-radius: 50%;
            background: currentColor;
            animation: pulse 2s infinite;
        }
        
        @keyframes pulse {
            0%, 100% { opacity: 1; }
            50% { opacity: 0.5; }
        }
        
        .badge {
            display: inline-block;
            padding: 4px 10px;
            background: rgba(79, 172, 254, 0.2);
            border-radius: 10px;
            font-size: 0.8rem;
            color: #4facfe;
        }
        
        @media (max-width: 600px) {
            .container {
                padding: 10px;
            }
            
            .header h1 {
                font-size: 1.8rem;
            }
        }
    </style>
</head>
<body>
    <div class="container">
        <div class="header">
            <h1>rsnt</h1>
            <p>ntfy-compatible notification server</p>
        </div>

        <div class="card">
            <div class="card-header">发布消息</div>
            <div class="form-group">
                <label for="topic">主题</label>
                <input type="text" id="topic" placeholder="输入主题名称，多个主题用逗号分隔">
            </div>
            <div class="form-group">
                <label for="title">标题 (可选)</label>
                <input type="text" id="title" placeholder="消息标题">
            </div>
            <div class="form-group">
                <label for="priority">优先级</label>
                <select id="priority">
                    <option value="3" selected>Normal (3)</option>
                    <option value="1">Low (1)</option>
                    <option value="2">Below Normal (2)</option>
                    <option value="4">High (4)</option>
                    <option value="5">Emergency (5)</option>
                </select>
            </div>
            <div class="form-group">
                <label for="message">消息内容</label>
                <textarea id="message" placeholder="输入消息内容"></textarea>
            </div>
            <button class="btn btn-primary" onclick="publishMessage()">发送消息</button>
        </div>

        <div class="card">
            <div class="card-header">
                订阅消息
                <span id="connection-status" class="status disconnected">未连接</span>
            </div>
            <div class="form-group">
                <label for="subscribe-topic">订阅主题</label>
                <input type="text" id="subscribe-topic" placeholder="输入要订阅的主题">
            </div>
            <div class="btn-group">
                <button class="btn btn-success" onclick="subscribe()">订阅</button>
                <button class="btn btn-danger" onclick="unsubscribe()">取消订阅</button>
            </div>
            <br>
            <div class="message-list" id="message-list">
                <div style="text-align: center; color: #666; padding: 20px;">
                    订阅主题后，消息将显示在这里
                </div>
            </div>
        </div>
    </div>

    <script>
        let eventSource = null;

        async function publishMessage() {
            const topic = document.getElementById('topic').value.trim();
            const title = document.getElementById('title').value.trim();
            const priority = document.getElementById('priority').value;
            const message = document.getElementById('message').value.trim();

            if (!topic || !message) {
                alert('请填写主题和消息内容');
                return;
            }

            try {
                const response = await fetch(`/${topic}`, {
                    method: 'POST',
                    headers: {
                        'Content-Type': 'text/plain',
                        ...(title && { 'Title': title }),
                        'Priority': priority
                    },
                    body: message
                });

                if (response.ok) {
                    document.getElementById('message').value = '';
                    document.getElementById('title').value = '';
                    console.log('消息发送成功');
                } else {
                    console.error('发送失败: ' + response.status);
                }
            } catch (error) {
                console.error('发送失败: ' + error.message);
            }
        }

        function subscribe() {
            const topic = document.getElementById('subscribe-topic').value.trim();
            
            if (!topic) {
                alert('请输入要订阅的主题');
                return;
            }

            unsubscribe();

            eventSource = new EventSource(`/${topic}/sse`);
            
            eventSource.onopen = function() {
                document.getElementById('connection-status').className = 'status connected';
                document.getElementById('connection-status').textContent = '已连接';
                document.getElementById('message-list').innerHTML = '';
            };

            eventSource.onmessage = function(event) {
                try {
                    const data = JSON.parse(event.data);
                    displayMessage(data);
                } catch (e) {
                    console.error('解析消息失败:', e);
                }
            };

            eventSource.onerror = function() {
                document.getElementById('connection-status').className = 'status disconnected';
                document.getElementById('connection-status').textContent = '连接断开';
            };
        }

        function unsubscribe() {
            if (eventSource) {
                eventSource.close();
                eventSource = null;
                document.getElementById('connection-status').className = 'status disconnected';
                document.getElementById('connection-status').textContent = '未连接';
            }
        }

        function displayMessage(msg) {
            const messageList = document.getElementById('message-list');
            const messageDiv = document.createElement('div');
            messageDiv.className = 'message';
            
            const priorityColors = {
                1: '#999',
                2: '#aaa',
                3: '#4facfe',
                4: '#f39c12',
                5: '#e74c3c'
            };

            const time = new Date(msg.time * 1000);
            const timeStr = time.toLocaleString('zh-CN');

            messageDiv.innerHTML = `
                <div class="message-header">
                    <span class="message-title">${msg.title || '无标题'}</span>
                    <span class="message-time">${timeStr}</span>
                </div>
                <div class="message-content">${escapeHtml(msg.message)}</div>
                <div style="display: flex; gap: 10px; margin-top: 8px;">
                    <span class="message-priority" style="color: ${priorityColors[msg.priority] || '#4facfe'}">
                        Priority: ${msg.priority || 3}
                    </span>
                    <span class="badge">${msg.topic}</span>
                </div>
            `;

            messageList.insertBefore(messageDiv, messageList.firstChild);
        }

        function escapeHtml(text) {
            const div = document.createElement('div');
            div.textContent = text;
            return div.innerHTML;
        }

        window.addEventListener('beforeunload', function() {
            unsubscribe();
        });
    </script>
</body>
</html>
    "#;

    ([("Content-Type", "text/html")], html)
}