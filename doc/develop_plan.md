# lkmotor-rs 開発計画

プロトコルドキュメント（`ref/`）、現在の実装（`crates/`）、設計仕様書（`doc/spec_from_manual.md`）を照合した結果に基づく実施項目一覧。

## 現状サマリ

- **RS485**: 24 コマンド中 **9 実装**（うち `0x9A` はバグあり）
- **CAN**: 29 コマンド中 **0 実装**（トランスポート層自体が未着手）
- **既知バグ**: `parse_state1()` バイトレイアウト誤り、電圧スケール 10 倍誤り、`MotorState1` フィールド欠落、`encode_torque_current()` の MG ハードコード

---

## 🔴 P1: バグ修正（合計 1〜2 時間）

[doc/spec_from_manual.md](spec_from_manual.md) §7.1 で既知化されているもののコード未修正分。

### P1-1. `parse_state1()` のバイトレイアウト誤り

- **場所**: [crates/lkmotor-protocol/src/response.rs:39](../crates/lkmotor-protocol/src/response.rs#L39)
- **仕様** ([ref/rs485_protocol_desc_en.md](../ref/rs485_protocol_desc_en.md) §1):
  - `DATA[1]` モータ温度
  - `DATA[1..3]` バス電圧
  - `DATA[3..5]` バス電流
  - `DATA[5]` motorState
  - `DATA[6]` errorState
- **実装の問題**: 電流・motorState フィールド自体が欠落。電圧の参照位置も 2 バイトずれている。
- **対応**:
  - `[data[3], data[4]]` → `[data[1], data[2]]` に修正
  - `current_lsb: i16`, `motor_state: u8` フィールドを `MotorState1` に追加
  - `voltage 24V (0xF0 0x00) / current 5A (0xE8 0x03) / motorState 0x00` 等、仕様書の値で単体テストを追加

### P1-2. 電圧スケール 10 倍誤り

- **場所**: [crates/lkmotor-protocol/src/response.rs:24](../crates/lkmotor-protocol/src/response.rs#L24), [:34](../crates/lkmotor-protocol/src/response.rs#L34)
- **問題**: コメント「0.1 V/LSB」、`voltage_v()` が `* 0.1` → 24V 電源が 2.4V と読まれる。
- **仕様**: `0.01 V/LSB` (centi-volt)
- **対応**: スケール定数を `0.01` に、コメント・docstring を「0.01 V/LSB (centi-volt)」へ更新。既存テストの期待値も合わせて修正。

### P1-3. `MotorState1` 構造体の欠落フィールド追加

- **場所**: [crates/lkmotor-protocol/src/response.rs:21-36](../crates/lkmotor-protocol/src/response.rs#L21-L36)
- **追加**:
  - `pub current_lsb: i16` （0.01 A/LSB）
  - `pub motor_state: u8` （`0x00`=オン / `0x10`=オフ）
  - `pub fn current_amps(&self) -> f32` （当面 MG ハードコード、P3 で `MotorModel` 経由に置換）

### P1-4. `encode_torque_current()` の MG 専用ハードコード

- **場所**: [crates/lkmotor-protocol/src/request.rs:66-78](../crates/lkmotor-protocol/src/request.rs#L66-L78)
- **問題**: `const SCALE: f32 = 2048.0 / 33.0;` は MG 専用。MF (`±16.5 A`) で使うとスケールが 2 倍ずれる。
- **暫定対応**: 現状は MG 固定であることを docstring に明記。完全な解決は P3 で `MotorModel` を引数に取る形へ。

---

## 🟠 P2: RS485 コマンドカバレッジ拡充（合計 3〜4 時間）

未実装の 15 コマンドを優先度順に。

### 高優先

| コード | コマンド | 必要なもの |
|---|---|---|
| `0xA2` len=6 | 速度+トルク制限 | `encode_speed_with_torque_limit(motor_id, speed_i32, iq_limit_i16)` 追加 |
| `0xC0` | 制御パラメータ読み取り | request + response パーサ + driver メソッド `read_control_param(motor_id, param_id) -> Result<u32>` |
| `0xC1` | 制御パラメータ書き込み | request + response パーサ + driver メソッド `write_control_param(motor_id, param_id, value)` + Kp/Ki/Kd ヘルパ |
| `0x90` | エンコーダ読み取り | request (encoder_type byte) + `uint32` response パーサ |
| `0xA1` | トルク閉ループ | encoder 層実装済み。**driver メソッドの公開のみ**で利用可 |

### 中優先

| コード | コマンド | 必要なもの |
|---|---|---|
| `0xA5` / `0xA6` | 単回転位置 1/2 | `direction (uint8) + angle (uint32, 3 バイト使用)` のレイアウトに注意 |
| `0xA7` / `0xA8` | 増分位置 1/2 | `int32` delta、`0xA8` は `maxSpeed` のバイトマッピングが原文不整合（`+1` 重複・`+0` 欠落）— 実機検証必要 |
| `0x9D` | モータ状態 3（相電流） | MS は対象外。`iA`/`iB`/`iC` の `int16` × 3 |
| `0x92` | 多回転角度読み取り | `int64` response。**仕様書原文 byte 7 に `+6` typo**（本来 `+7`）— ファーム実機で確認の上実装 |
| `0x94` | 単回転角度読み取り | `uint32` (0〜36000-1) |

### 低優先

| コード | コマンド | 必要なもの |
|---|---|---|
| `0x8C` | ブレーキ制御 | 制御値 `0x00`/`0x01`/`0x10` の3種を扱う request/response |
| `0x9B` | エラーフラグクリア | `encode_simple()` で対応可、driver メソッド追加のみ |
| `0x19` | 現在位置をゼロ点に（ROM） | request + `uint16` `encoderZero` response |
| `0x95` | 現在位置をゼロ点に（RAM） | request + 自エコー応答。**原文チェックサム範囲が `DATA[0..3]` だが本来 `DATA[0..6]` の可能性**—実機検証必要 |

---

## 🟡 P3: `MotorModel` 抽象化（2 時間）

すべてのスケーリングが MG 前提でハードコード。

### 影響箇所

| 定数 | 場所 | 現状 | モデル別あるべき値 |
|---|---|---|---|
| `iq_scale` | [request.rs:71](../crates/lkmotor-protocol/src/request.rs#L71) | `2048/33` (MG) | MF: `2048/16.5` |
| `current_scale` | [response.rs:67](../crates/lkmotor-protocol/src/response.rs#L67) | `33/2048` (MG) | MF: `16.5/2048` |
| `encoder_max` | [response.rs:73](../crates/lkmotor-protocol/src/response.rs#L73) | `16384` (14bit) | 15bit: 32768 / 16bit: 65536 / 18bit: 262144 |
| トルク制限範囲 | （暗黙） | 0〜2000 | MS: 0〜850 |
| オープンループ範囲 | （未実装） | — | MS: −850〜850（他機種は対象外） |

### 設計

新規ファイル `crates/lkmotor-protocol/src/model.rs`:

```rust
pub enum MotorModel { MS, MF, MG, MH, MHF, RmdX6, RmdX8 }

impl MotorModel {
    pub fn max_torque_amps(&self) -> Option<f32>;   // MS: None, MF: 16.5, MG: 33
    pub fn max_torque_raw(&self) -> i16;            // 共通 2048 だが将来差分対応
    pub fn encoder_bits(&self) -> u8;               // 14 / 15 / 16 / 18
    pub fn supports_torque_loop(&self) -> bool;     // MS は false
    pub fn supports_open_loop(&self) -> bool;       // MS のみ true
    pub fn max_torque_limit(&self) -> i16;          // MS: 850, 他: 2000
}
```

P1 のバグ修正と同じ PR で導入すれば API 破壊が 1 回で済む。

---

## 🟢 P4: CAN トランスポート（1 日〜）

README の最大 TODO 項目。RS485 と差分が大きい。

### 仕様差分（[ref/can_protocol_desc_en.md](../ref/can_protocol_desc_en.md) より）

- **識別子**: `0x140 + motor_id`（11bit 標準フレーム）
- **フレーム**: 固定 8 バイト DATA、内部チェックサム無し（CAN CRC に委任）
- **`maxSpeed` 単位**: RS485=`uint32, 0.01 dps/LSB` vs CAN=`uint16, 1 dps/LSB` → **同じ関数で共有不可**
- **多回転位置1 (`0xA3`)**: RS485=`int64` vs CAN=`int32` → 型自体が違う
- **多回転角度 (`0x92`)**: CAN は `int64` の 7 バイト分のみ返送（ビット 56-63 欠落）

### CAN 専用追加コマンド 5 個

| コード | コマンド | 備考 |
|---|---|---|
| `0x18` | エンコーダ校正 | ROM へ書き込み。校正中は数秒回転 |
| `0x40` | 設定パラメータ読み取り | バス種別、ID、ボーレート等 |
| `0x42` | 設定パラメータ書き込み | RAM のみ。`0x44` で ROM へ確定 |
| `0x44` | 設定パラメータ保存 | `DATA[1]=0x05, DATA[2]=0xFA` 固定値 |
| `0x07` | モータ再起動 | **応答なし** |

### 段階的アプローチ

1. `Transport` トレイトを切り出し、`Rs485Driver` を `MotorDriver<T: Transport>` に refactor
2. `socketcan` (Linux) でスタブ実装 + 識別子マッピングのテストを先に通す（`MotorId(5)` → `0x145` 等）
3. CAN 専用コマンド 5 個を追加（`Command` enum 拡張）
4. payload に差分があるコマンド（速度、多回転位置、`maxSpeed`）を内部で別関数化
5. CAN サンプル ([ref/CAN_20240814163302f_en.txt](../ref/CAN_20240814163302f_en.txt)) を再生するインテグレーションテスト

### `Transport` トレイト案

```rust
pub trait Transport: Send {
    fn send(&mut self, data: &[u8]) -> io::Result<()>;
    fn recv(&mut self, buf: &mut [u8]) -> io::Result<usize>;
}
```

---

## ⚪ P5: その他改善

- [README.md](../README.md) ステータスチェックを実装状況に合わせて更新（State 1 BROKEN、PID 未実装、CAN 未実装、`MotorModel` 未実装）
- [doc/spec_from_manual.md](spec_from_manual.md) §7.2 の「未実装表」を実装済みコマンドに合わせて更新
- ハードウェア soak test の枠組み（モックでも良いので CI で回せる形）
- 単体テストカバレッジ向上（少なくとも各 `encode_*` / `parse_*` 関数 1 ケース）

---

## 推奨される進め方

| 順 | スコープ | 工数 |
|---|---|---|
| **PR #1** | P1 全部（バグ修正）+ P3（`MotorModel` enum 導入） | 半日 |
| **PR #2** | P2 高優先（`0xA2` len=6、`0xC0`/`0xC1`、`0x90`、`0xA1` driver 公開） | 半日〜1日 |
| **PR #3** | P2 中優先（単回転、増分、状態3、角度読み取り） | 半日 |
| **PR #4** | P4 の段階 1〜2（`Transport` トレイト + CAN スタブ） | 1日 |
| **PR #5** | P4 の段階 3〜5（CAN 専用コマンド + 差分対応 + 結合テスト） | 1〜2日 |
| **PR #6** | P2 低優先（ブレーキ、エラーフラグクリア、ゼロ点設定）+ P5 | 半日 |

PR #1 から着手するのが最も安全。テストで検証しやすく、API 破壊も初回 1 回で済む。

---

## 実機検証が必要な項目

ファームウェアと突き合わせて確定させる必要がある原文の不整合:

1. **コマンド `0x92` 多回転角度** — RS485 仕様書の `DATA[7] = +6`（本来 `+7` のはず）
2. **コマンド `0xA8` 増分位置 2** — RS485 仕様書の `maxSpeed` バイトマッピング (`+1` 重複・`+0` 欠落)
3. **コマンド `0x95` ゼロ点 RAM 設定** — RS485 仕様書のチェックサム範囲が `DATA[0..3]`（本来 `DATA[0..6]` の可能性）
4. **コマンド `0x92` CAN 版** — `int64` の 7 バイトのみ返送される仕様（ビット 56-63 欠落）が意図的か typo か

これらは実機で actually 何が返ってくるか・受け付けるかを確認してから実装を確定させる。
