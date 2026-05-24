use log;
use std::io::{Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::Mutex;
use std::thread;
use tauri::Emitter;

// 存储客户端地址的全局变量
static CLIENT_ADDRESS: Mutex<Option<IpAddr>> = Mutex::new(None);

// 处理单个TCP连接
fn handle_client(mut stream: TcpStream, app: tauri::AppHandle) {
    log::info!("收到来自 {} 的TCP连接", stream.peer_addr().unwrap());

    // 存储客户端IP地址（不包含端口）
    {
        let mut client_addr = CLIENT_ADDRESS.lock().unwrap();
        *client_addr = Some(stream.peer_addr().unwrap().ip());
    }

    let mut buffer = [0; 1024];
    loop {
        match stream.read(&mut buffer) {
            Ok(0) => {
                // 连接关闭
                log::info!("客户端连接已关闭");
                break;
            }
            Ok(n) => {
                let message = String::from_utf8_lossy(&buffer[..n]);
                log::info!("收到消息: {}", message);

                // 处理播放请求
                if message.starts_with("PLAY:") {
                    let rocket_id_str = message.trim_start_matches("PLAY:").trim();
                    if let Ok(rocket_id) = rocket_id_str.parse::<i32>() {
                        log::info!("收到播放请求，火箭ID: {}", rocket_id);
                        // 向前端发送播放事件（发送火箭ID）
                        app.emit("play-video", rocket_id).expect("发送播放事件失败");

                        // 发送回应
                        let response = format!("PLAYING:{}", rocket_id);
                        stream.write_all(response.as_bytes()).expect("发送回应失败");
                        log::info!("已开始播放视频");
                    } else {
                        log::warn!("无效的火箭ID: {}", rocket_id_str);
                        let response = format!("ERROR:无效的火箭ID: {}", rocket_id_str);
                        stream.write_all(response.as_bytes()).expect("发送回应失败");
                    }
                }
                // 处理心跳请求
                else if message.trim() == "HEARTBEAT" {
                    log::info!("收到TCP心跳请求");
                    // 发送心跳回应
                    let response = "HEARTBEAT_ACK";
                    stream
                        .write_all(response.as_bytes())
                        .expect("发送心跳回应失败");
                    log::info!("已发送TCP心跳回应");
                }
                // 处理火箭选择请求
                else if message.starts_with("SELECT_ROCKET:") {
                    let rocket_id_str = message.trim_start_matches("SELECT_ROCKET:").trim();
                    if let Ok(rocket_id) = rocket_id_str.parse::<i32>() {
                        log::info!("收到火箭选择请求: ID = {}", rocket_id);

                        // 向前端发送火箭选择事件
                        app.emit("select-rocket", rocket_id)
                            .expect("发送火箭选择事件失败");

                        // 发送回应
                        let response = format!("SELECTED_ROCKET:{}", rocket_id);
                        stream.write_all(response.as_bytes()).expect("发送回应失败");
                        println!("已选择火箭: ID = {}", rocket_id);
                    }
                }
                // 处理音量设置请求
                else if message.starts_with("VOLUME:") {
                    let volume_str = message.trim_start_matches("VOLUME:").trim();
                    if let Ok(volume) = volume_str.parse::<i32>() {
                        log::info!("收到音量设置请求: {}%", volume);
                        
                        // 向前端发送音量设置事件
                        app.emit("set-volume", volume)
                            .expect("发送音量设置事件失败");

                        // 发送回应
                        let response = format!("VOLUME_SET:{}", volume);
                        stream.write_all(response.as_bytes()).expect("发送回应失败");
                        log::info!("已设置音量: {}%", volume);
                    } else {
                        log::warn!("无效的音量值: {}", volume_str);
                        let response = format!("ERROR:无效的音量值: {}", volume_str);
                        stream.write_all(response.as_bytes()).expect("发送回应失败");
                    }
                }
                // 处理停止播放请求
                else if message.trim() == "STOP" {
                    log::info!("收到停止播放请求");
                    
                    // 向前端发送停止播放事件
                    app.emit("stop-video", ())
                        .expect("发送停止播放事件失败");

                    // 发送回应
                    let response = "STOPPED";
                    stream.write_all(response.as_bytes()).expect("发送回应失败");
                    log::info!("已停止播放视频");
                }
                // 处理拆解火箭请求
                else if message.starts_with("DISASSEMBLE_ROCKET:") {
                    let rocket_id_str = message.trim_start_matches("DISASSEMBLE_ROCKET:").trim();
                    if let Ok(rocket_id) = rocket_id_str.parse::<i32>() {
                        log::info!("收到拆解火箭请求: ID = {}", rocket_id);

                        // 向前端发送拆解火箭事件
                        app.emit("disassemble-rocket", rocket_id)
                            .expect("发送拆解火箭事件失败");

                        // 发送回应
                        let response = format!("DISASSEMBLING_ROCKET:{}", rocket_id);
                        stream.write_all(response.as_bytes()).expect("发送回应失败");
                        println!("正在拆解火箭: ID = {}", rocket_id);
                    }
                }
                // 处理退出拆解请求
                else if message.trim() == "EXIT_DISASSEMBLE" {
                    log::info!("收到退出拆解请求");

                    // 向前端发送退出拆解事件
                    app.emit("exit-disassemble", ())
                        .expect("发送退出拆解事件失败");

                    // 发送回应
                    let response = "EXITED_DISASSEMBLE";
                    stream.write_all(response.as_bytes()).expect("发送回应失败");
                    println!("已退出拆解模式");
                }
            }
            Err(e) => {
                log::error!("读取错误: {}", e);
                break;
            }
        }
    }
}

// 启动UDP服务用于服务发现和心跳检测
#[tauri::command]
fn start_udp_server() -> String {
    let socket = UdpSocket::bind("0.0.0.0:5678").expect("无法绑定UDP端口");
    println!("UDP服务已启动，监听端口 5678（服务发现和心跳检测）");

    // 创建一个线程来处理UDP消息
    thread::spawn(move || {
        let mut buf = [0; 1024];
        loop {
            match socket.recv_from(&mut buf) {
                Ok((amt, src)) => {
                    let msg = String::from_utf8_lossy(&buf[..amt]);
                    println!("收到来自 {} 的UDP消息: {}", src, msg);

                    // 处理发现请求
                    if msg.trim() == "DISCOVER" {
                        let response = "ROCKET_PLAYER_SERVICE";
                        socket
                            .send_to(response.as_bytes(), src)
                            .expect("发送回应失败");
                        println!("已回应发现请求");
                    }
                    // 处理心跳请求
                    else if msg.trim() == "HEARTBEAT" {
                        let response = "HEARTBEAT_ACK";
                        socket
                            .send_to(response.as_bytes(), src)
                            .expect("发送回应失败");
                        println!("已回应心跳请求");
                    }
                }
                Err(e) => {
                    println!("UDP接收错误: {}", e);
                }
            }
        }
    });

    "UDP服务已启动，监听端口 5678（服务发现和心跳检测）".to_string()
}

// 启动TCP服务用于数据通信
#[tauri::command]
fn start_tcp_server(app: tauri::AppHandle) -> String {
    let listener = TcpListener::bind("0.0.0.0:5679").expect("无法绑定TCP端口");
    println!("TCP服务已启动，监听端口 5679（数据通信）");

    // 创建一个线程来处理TCP连接
    thread::spawn(move || {
        for stream in listener.incoming() {
            match stream {
                Ok(stream) => {
                    // 为每个连接创建一个新线程
                    let app_clone = app.clone();
                    thread::spawn(move || {
                        handle_client(stream, app_clone);
                    });
                }
                Err(e) => {
                    println!("连接错误: {}", e);
                }
            }
        }
    });

    "TCP服务已启动，监听端口 5679（数据通信）".to_string()
}

#[tauri::command]
fn video_playback_completed() -> Result<String, String> {
    log::info!("收到视频播放完成通知");

    // 获取客户端IP地址
    let client_address = CLIENT_ADDRESS.lock().unwrap();

    if let Some(ip) = *client_address {
        // 连接到客户端的TCP服务器（端口4740）
        let tcp_addr = SocketAddr::new(ip, 5680);
        match TcpStream::connect(tcp_addr) {
            Ok(mut stream) => {
                let message = "VIDEO_COMPLETED";
                match stream.write_all(message.as_bytes()) {
                    Ok(_) => {
                        log::info!("已向客户端发送视频播放完成通知");
                        Ok("通知已发送".to_string())
                    }
                    Err(e) => {
                        log::error!("发送视频播放完成通知失败: {}", e);
                        Err(format!("发送失败: {}", e))
                    }
                }
            }
            Err(e) => {
                log::error!("创建TCP连接失败: {}", e);
                Err(format!("创建连接失败: {}", e))
            }
        }
    } else {
        log::warn!("没有存储的客户端地址");
        Err("没有客户端地址".to_string())
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(tauri_plugin_log::log::LevelFilter::Info)
                .build(),
        )
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(tauri_plugin_log::log::LevelFilter::Info)
                .build(),
        )
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(tauri_plugin_log::log::LevelFilter::Info)
                .build(),
        )
        .plugin(
            tauri_plugin_log::Builder::new()
                .target(tauri_plugin_log::Target::new(
                    tauri_plugin_log::TargetKind::LogDir {
                        file_name: Some("logs".to_string()),
                    },
                ))
                .build(),
        )
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            start_udp_server,
            start_tcp_server,
            video_playback_completed,
        ]);

    let app_instance = app
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    // 启动UDP服务，用于服务发现和心跳检测
    start_udp_server();

    // 启动TCP服务，用于数据通信
    start_tcp_server(app_instance.handle().clone());

    // 运行应用
    app_instance.run(|_, _| {});
}
