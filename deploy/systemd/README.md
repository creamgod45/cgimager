# CGImager systemd 部署範本

預設假設打包目錄部署於 `/opt/cgimager`、執行使用者為 `www-data`；請依實際主機路徑與使用者調整 `WorkingDirectory`、`ExecStart`、`User`、`Group`。

> 兩種模式**擇一**啟用即可，不要同時啟用 `cgimager-all.service` 與拆分服務。

## 模式一：單一服務一次全開（適合單機小型部署）

```bash
sudo cp cgimager-all.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now cgimager-all.service
```

也可以直接手動在打包目錄執行：

```bash
./server serve:all --queues=search,default --workers=1
```

## 模式二：拆分成多個獨立 systemd 服務（正式環境推薦）

可獨立重啟、獨立查看日誌，並透過 `cgimager-worker@<編號>` 自由增減 worker 數量：

```bash
sudo cp cgimager.target cgimager-web.service cgimager-worker@.service cgimager-scheduler.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now cgimager-web.service cgimager-scheduler.service cgimager-worker@1.service cgimager.target
```

需要多開 worker（例如 3 支並行處理 PDF／文件全文索引）：

```bash
sudo systemctl enable --now cgimager-worker@{1..3}.service
```

更新 binary 後整組重啟：

```bash
sudo systemctl restart cgimager.target
```
