import { useRef, useState, useEffect } from "react";
import { invoke, convertFileSrc } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { info, error } from "@tauri-apps/plugin-log";
import "./App.css";
// 前端代码示例
import { resolveResource } from '@tauri-apps/api/path';

// import FY1Video from "./assets/videos/FY-1.mp4"
// import MZVideo from "./assets/videos/MZ.mp4"
// import CE1Video from "./assets/videos/CE-1.mp4"
// import CE4Video from "./assets/videos/CE-4.mp4"
// import CE5Video from "./assets/videos/CE-5.mp4"
// import BD1Video from "./assets/videos/BD-1.mp4"
// import BD3Video from "./assets/videos/BD-3.mp4"
// import DFH1Video from "./assets/videos/DFH-1.mp4"
// import DFH2Video from "./assets/videos/DFH-2.mp4"
// import SZ1Video from "./assets/videos/SZ-1.mp4"
// import SZ5Video from "./assets/videos/SZ-5.mp4"
// import TG1Video from "./assets/videos/TG-1.mp4"
// import TGSVideo from "./assets/videos/TG-S.mp4"
// import YTVideo from "./assets/videos/YT.mp4"
// import WKVideo from "./assets/videos/WK.mp4"
// import TZ1Video from "./assets/videos/TZ-1.mp4"
// import TW1Video from "./assets/videos/TW-1.mp4"
// import ZRVideo from "./assets/videos/ZR.mp4"
// import XHVideo from "./assets/videos/XH.mp4"
// import KF1Video from "./assets/videos/KF-1.mp4"
// import QQ2Video from "./assets/videos/QQ-2.mp4"
// import CZ5Video from "./assets/videos/CZ-5.mp4"
// import CZ3BVideo from "./assets/videos/CZ-3B.mp4"
// import XuntianVideo from "./assets/videos/Xuntian.mp4"



const data = [
  {
    id: 1,
    code: "DFH-1",
    video: "videos/DFH-1.mp4",
  },
  {
    id: 2,
    code: "DFH-2",
    video: "videos/DFH-2.mp4",
  },
  {
    id: 3,
    code: "FY-1",
    video: "videos/FY-1.mp4",
  },
  {
    id: 4,
    code: "BD-1",
    video: "videos/BD-1.mp4",
  },
  {
    id: 5,
    code: "SZ-1",
    video: "videos/SZ-1.mp4",
  },
  {
    id: 6,
    code: "SZ-5",
    video: "videos/SZ-5.mp4",
  },
  {
    id: 7,
    code: "CE-1",
    video: "videos/CE-1.mp4",
  },
  {
    id: 8,
    code: "TG-1",
    video: "videos/TG-1.mp4",
  },
  {
    id: 9,
    code: "YT",
    video: "videos/YT.mp4",
  },
  {
    id: 10,
    code: "WK",
    video: "videos/WK.mp4",
  },
  {
    id: 11,
    code: "MZ",
    video: "videos/MZ.mp4",
  },
  {
    id: 12,
    code: "TZ-1",
    video: "videos/TZ-1.mp4",
  },
  {
    id: 13,
    code: "CE-4",
    video: "videos/CE-4.mp4",
  },
  {
    id: 14,
    code: "BD-3",
    video: "videos/BD-3.mp4",
  },
  {
    id: 15,
    code: "CE-5",
    video: "videos/CE-5.mp4",
  },
  {
    id: 16,
    code: "TW-1",
    video: "videos/TW-1.mp4",
  },
  {
    id: 17,
    code: "ZR",
    video: "videos/ZR.mp4",
  },
  {
    id: 18,
    code: "XH",
    video: "videos/XH.mp4",   
  },
  {
    id: 19,
    code: "TG-S",
    video: "videos/TG-S.mp4",
  },
  {
    id: 20,
    code: "KF-1",
    video: "videos/KF-1.mp4",
  },
  {
    id: 21,
    code: "QQ-2",
    video: "videos/QQ-2.mp4",
  },
  {
    id: 22,
    code: "CZ-5",
    video: "videos/CZ-5.mp4",
  },
  {
    id: 23,
    code: "CZ-3B",
    video: "videos/CZ-3B.mp4",
  },
  {
    id: 24,
    code: "Xuntian",
    video: "videos/Xuntian.mp4",
  },
]

function App() {
  const [currentView, setCurrentView] = useState<'video' | 'home'>('home');
  const [src, setSrc] = useState<string>('');
  const videoRef = useRef<HTMLVideoElement>(null);

  useEffect(() => {
    // 监听播放事件
    const unlistenPlay = listen<number>("play-video", async (event) => {
      const rocketId = event.payload;
      info("[View] 收到播放事件，火箭ID:" + rocketId);
      // 根据火箭ID获取火箭数据
      const item = data.find(r => r.id === rocketId);
      if (item) {
        info("当前视频状态:" + item.id);
        setCurrentView('video');
        const resPath = await resolveResource(item.video)
        let videoUrl = convertFileSrc(resPath)
        setSrc(videoUrl);
        
      }
    });

    // 监听音量设置事件
    const unlistenVolume = listen<number>("set-volume", (event) => {
      const volume = event.payload;
      info("[View] 收到音量设置事件，音量:" + volume);
      if (videoRef.current) {
        // 音量范围是0-1，所以需要将百分比转换为小数
        videoRef.current.volume = volume / 100;
        info("已设置视频音量:" + (volume / 100));
      }
    });

    // 监听停止播放事件
    const unlistenStop = listen("stop-video", () => {
      info("[View] 收到停止播放事件");
      if (videoRef.current) {
        videoRef.current.pause();
        videoRef.current.currentTime = 0;
        info("已停止视频播放");
      }
      // 切换到首页
      setCurrentView('home');
      setSrc('');
    });

    // 清理监听器
    return () => {
      unlistenPlay.then((unlistenFn) => unlistenFn());
      unlistenVolume.then((unlistenFn) => unlistenFn());
      unlistenStop.then((unlistenFn) => unlistenFn());
    };
  }, []);

  // 当src变化时，播放视频
  useEffect(() => {
    if (src && videoRef.current) {
      // 等待视频元素加载新的源
      videoRef.current.load();
      videoRef.current.currentTime = 0;
      videoRef.current.play().catch(err => {
        error(`视频播放失败: ${err instanceof Error ? err.message : String(err)}`);
      });
    }
  }, [src]);

   // 视频播放完成处理
  const handleVideoEnded = () => {
    info("视频播放完成");
    // 切换到火箭发射成功页面
    setCurrentView('home');
    setSrc('');
    invoke("video_playback_completed")
  }; 

  return (
    <main className="container">
      {currentView === 'home' && (
        <div className="home-container"></div>
      )}
      {currentView === 'video' && (
        <div className="video-container">
          <video 
            ref={videoRef} 
            width="100%" 
            height="100%"
            src={src}
            onEnded={handleVideoEnded}
          >
           {/* <source src={src} type="video/mp4" /> */}
          </video>
        </div>
      )}
    </main>
  );
}

export default App;
