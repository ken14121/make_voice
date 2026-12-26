# ライセンス台帳

- 確認日:2026-12-26
- 状態:**承認済み(2026-12-26)**。版は確認時点の最新で、採用時に固定して再確認する
- 本書は技術者による整理で、法律相談ではない。有償配布の前に専門家の確認を勧める

## 1. 方針

- コード、重み、学習データ、声、効果音を別々に確認する。
- MIT、BSD、Apache-2.0、ISC、Zlib、0BSD、Unicode-3.0は採用可とする。
- GPL系・独自規約・MPL-2.0は、承認を得るまで組み込まない。
- 不明なものは使わない。

| 採否 | 意味 |
|---|---|
| 採用 | 使う |
| 承認待ち | 依頼者の判断が必要 |
| 保留 | 追加の確認が必要。それまで組み込まない |
| 不採用 | 使わない |

## 2. 個別に承認を取るもの

### 2.1 MPL-2.0の5部品 → 承認済み(2026-12-26、改変しない条件)

Tauri 2を使うと、次の5部品が自動的に含まれる(依存関係を解決して確認)。

| 名称 | 版 | 含まれる経路 |
|---|---|---|
| cssparser | 0.38.0 | tauri → tauri-utils → dom_query |
| cssparser-macros | 0.7.1 | 同上 |
| selectors | 0.41.0 | 同上 |
| dtoa-short | 0.3.5 | 同上 |
| option-ext | 0.2.0 | tauri → dirs |

- **影響:** 公開義務は、その部品のファイルを改変した場合の該当ファイルに限られる。本アプリのコードを公開する義務は生じず、有償配布もできる。
- **義務:** ライセンスの表示と、部品のソースの入手先の案内。
- 避けるには、Tauri自体をやめる必要がある。改変が必要になったら、改めて承認を取る。
- 原文:https://www.mozilla.org/en-US/MPL/2.0/

### 2.2 Beatriceの推論ライブラリ

許諾を問い合わせる。詳細は4.1。

## 3. コード

直接使う主な部品。間接的なものは3.3。

### 3.1 MVP

| 名称 | 版 | 用途 | ライセンス | 商用 | 再配布 | 表記 | 採否 | 原文 |
|---|---|---|---|---|---|---|---|---|
| Tauri | 2.13.1 | 画面の土台 | Apache-2.0 / MIT | 可 | 可 | 要 | 採用 | https://github.com/tauri-apps/tauri |
| tauri-plugin-single-instance | 2.5.5 | 二重起動の防止 | Apache-2.0 / MIT | 可 | 可 | 要 | 採用 | https://github.com/tauri-apps/plugins-workspace |
| Svelte | 5.63.0 | 画面 | MIT | 可 | 可 | 要 | 採用 | https://github.com/sveltejs/svelte |
| TypeScript | 7.1.2 | 開発のみ | Apache-2.0 | 可 | 配布せず | 不要 | 採用 | https://github.com/microsoft/TypeScript |
| Vite | 8.4.6 | 開発のみ | MIT | 可 | 配布せず | 不要 | 採用 | https://github.com/vitejs/vite |
| windows | 0.101.0 | Windows API | MIT / Apache-2.0 | 可 | 可 | 要 | 採用 | https://github.com/microsoft/windows-rs |
| wasapi | 0.28.0 | 音声入出力 | MIT | 可 | 可 | 要 | 採用 | https://github.com/HEnquist/wasapi-rs |
| Signalsmith Stretch | 1.3.2 | ピッチ変換の候補 | MIT | 可 | 可 | 要 | 採用(比較対象) | https://github.com/Signalsmith-Audio/signalsmith-stretch/blob/main/LICENSE.txt |
| Signalsmith Linear | 確認時の最新 | 上の計算部品 | MIT | 可 | 可 | 要 | 採用 | https://github.com/Signalsmith-Audio/linear/blob/main/LICENSE.txt |
| signalsmith-stretch(Rust用) | 0.1.3 | 上の呼び出し | MIT | 可 | 可 | 要 | 不使用(自作の窓口で代替) | https://github.com/colinmarc/signalsmith-stretch-rs |
| cc | 1系 | C++のビルド | MIT / Apache-2.0 | 可 | 配布せず | 不要 | 採用 | https://github.com/rust-lang/cc-rs |
| Microsoft C++ 実行時ライブラリ | Visual Studio付属 | 実行に必要 | Microsoft独自 | 可(要確認) | 要確認 | ― | 検証用に使用。製品配布前に再配布条件の原文を確認 | https://learn.microsoft.com/en-us/visualstudio/releases/2022/redistribution |
| GCC実行時ライブラリ | ― | MinGWでのビルド時のみ | GPL-3.0(例外条項つき) | ― | ― | ― | **配布物に含めない**。開発中の動作確認だけに使う | https://gcc.gnu.org/onlinedocs/libstdc++/manual/license.html |
| rubato | 5.1.1 | サンプルレート変換 | MIT / Apache-2.0 | 可 | 可 | 要 | 採用 | https://github.com/HEnquist/rubato |
| realfft | 3.5.1 | 周波数解析 | MIT | 可 | 可 | 要 | 採用 | https://github.com/HEnquist/realfft |
| nnnoiseless | 0.5.2 | ノイズ抑制(RNNoise系) | BSD-3-Clause | 可 | 可 | 要 | 採用 | https://github.com/jneem/nnnoiseless/blob/HEAD/COPYING |
| rtrb | 0.4.1 | 待ちのない受け渡し | MIT / Apache-2.0 | 可 | 可 | 要 | 採用 | https://github.com/mgeier/rtrb |
| arc-swap | 1.9.5 | 設定の差し替え | MIT / Apache-2.0 | 可 | 可 | 要 | 採用 | https://github.com/vorner/arc-swap |
| interprocess | 2.4.11 | プロセス間通信 | 0BSD / Apache-2.0 | 可 | 可 | 要(Apache選択時) | 採用 | https://github.com/kotauskas/interprocess |
| serde / serde_json | 1.0.230 / 1.0.157 | 設定ファイル | MIT / Apache-2.0 | 可 | 可 | 要 | 採用 | https://github.com/serde-rs |
| tracing | 0.1.45 | 記録 | MIT | 可 | 可 | 要 | 採用 | https://github.com/tokio-rs/tracing |
| hound | 3.5.1 | WAV | Apache-2.0 | 可 | 可 | 要 | 採用 | https://github.com/ruuda/hound |
| assert_no_alloc | 1.1.2 | 開発時の検査 | BSD-1-Clause | 可 | 配布せず | 不要 | 採用 | https://github.com/Windfisch/rust-assert-no-alloc |
| cargo-deny / cargo-about | 0.22.3 / 0.9.3 | ライセンスの検査と一覧作成 | MIT / Apache-2.0 | 可 | 配布せず | 不要 | 採用 | https://github.com/EmbarkStudios |
| NSIS | ― | インストーラー | zlib(圧縮部は方式による) | 可 | 可 | 要 | 採用(zlib圧縮を使い、CPLのLZMAは避ける) | https://github.com/NSIS-Dev/nsis/blob/HEAD/COPYING |
| WebView2 Runtime | ― | 画面の表示 | Microsoft独自 | 可 | 条件付き | ― | OS付属のものを使用。同梱しない。Windows 10用の導入プログラムは採用前に条件を確認 | https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution |

### 3.2 v1.0の候補

| 名称 | 版 | 用途 | ライセンス | 採否と注意 | 原文 |
|---|---|---|---|---|---|
| ONNX Runtime | 1.32.0 | AI推論 | MIT | 候補。**公式ビルドは利用情報の送信が既定でON**。送信機能を外したビルドだけを使う | https://github.com/microsoft/onnxruntime/blob/main/docs/Privacy.md |
| ort | 2.0.0-rc.15 | 上の呼び出し | MIT / Apache-2.0 | 候補。正式版ではない。配布済みの実行ファイルを自動取得する機能は使わない | https://github.com/pykeio/ort |
| DirectML | 1.15.4 | GPU推論 | Microsoft独自 | 保留。アプリへの同梱は認められるが、「情報を収集しMicrosoftへ送ることがある」との条項があり、確認が必要 | https://www.nuget.org/packages/Microsoft.AI.DirectML/1.15.4/License |
| CUDA / TensorRT | ― | NVIDIA用GPU推論 | NVIDIA独自 | 保留。原文は未確認 | ― |
| VCClient v3の推論エンジン | v3 | AI推論の代替 | MIT | 保留。含まれる部品ごとの確認が必要 | https://github.com/w-okada/voice-changer/blob/HEAD/LICENSE |
| safetensors | 0.8.0 | モデルの読み込み | Apache-2.0 | 採用 | https://github.com/huggingface/safetensors |
| axum / tokio | 0.8.9 / 1.55.0 | ローカルAPI | MIT | 採用 | https://github.com/tokio-rs/axum |
| sonora | 0.3.0 | エコー対策 | BSD-3-Clause | 候補(WebRTC由来) | https://github.com/dignifiedquire/sonora |
| DeepFilterNet | 0.2.5 | 高品質なノイズ抑制 | MIT / Apache-2.0 | 保留。学習済みモデルの条件と学習データが未確認 | https://github.com/Rikorose/DeepFilterNet |
| Silero VAD | 確認時の最新 | 発話の検出 | MIT | 候補。重みの扱いを採用前に再確認 | https://github.com/snakers4/silero-vad/blob/HEAD/LICENSE |
| Windows Media Foundation | OS付属 | MP3・AAC等の読み込み | OSの機能 | 採用。FFmpegは同梱しない | ― |

### 3.3 間接的な部品の集計

3.1と3.2の主なRust部品を使う仮の構成で、Windows向けの依存関係を解決した(AI推論の部品は含まない)。合計357個。

- 大半はMIT、Apache-2.0、またはその選択式。
- ほかにUnicode-3.0が18個、BSD-3-Clauseが11個、Zlib、ISC、0BSDなど。
- **MPL-2.0は5個(2.1)。GPL・LGPL・AGPLは0個。**
- 各パッケージの申告に基づく集計で、中身を1つずつ読んだものではない。申告に現れない同梱物(WebView2の接続用ライブラリなど)は、フェーズ4で個別に確認する。

## 4. AIの重みと学習データ

| 対象 | コード | 重み | 学習データ | 採否 |
|---|---|---|---|---|
| Beatrice 2 公式モデル | 4.1 | 変換目的のみ無償。ファイルの再配布不可 | 公式サイトで一覧を公開 | 同梱しない。推論ライブラリの許諾後、利用者が公式サイトから入手 |
| ContentVec(HuBERT系) | MIT | 配布元の表記はMIT | 未確認 | **保留** |
| RVC配布の`hubert_base` | MIT | 置き場全体の表記はMIT。ファイル単位の出所は未確認 | 未確認 | **保留** |
| RVCの事前学習モデル | MIT | 同上 | VCTK約50時間(CC BY 4.0) | 保留。使う場合はVCTKの表記も必要 |
| RMVPEの重み | 元のコードはApache-2.0。学習した開発者の公開場所にはライセンスの記載なし | 置き場の表記はMIT | MIR-1K、PTDB、**M4Singer(CC BY-NC-SA 4.0、非商用)**を使用 | **不採用** |
| FCPE | MIT | 同じパッケージに同梱 | 未確認 | 保留 |
| CREPE | MIT | 同じパッケージに同梱 | 未確認 | 保留 |
| PESTO | LGPL-3.0 | ― | ― | 不採用 |
| Seed-VC | GPL-3.0 | GPL-3.0表記 | 未確認 | 不採用 |
| nnnoiselessの内蔵モデル | BSD-3-Clause | 同じパッケージに同梱 | 提供元の寄付音声とされるが、原文は未確認 | 採用。詳細は配布前に再確認 |

**RMVPEを使わない理由:** 非商用の素材で学習した重みに、元の条件が及ぶかは法的に定まっていない。将来の有償配布を妨げないため、安全側に倒す。代わりに、声の高さはDSP方式(YIN系)を自作して求める。

### 4.1 Beatriceの推論ライブラリ

| 根拠 | 内容 |
|---|---|
| VSTの同梱文書 | 非公開の推論ライブラリを含み、「Project Beatrice に個別の許諾を得た場合を除き、各国の法で認められた範囲を超えてこれを利用することはできません」 |
| 公式Q&A | 「公式推論ライブラリを利用する場合は、Project Beatrice にお問い合わせください」 |
| 前例 beatrice-client | 許諾を受けて利用。範囲は「開発に要する合理的な範囲での利用」と「改変せずに頒布・譲渡する行為のみ」。超える場合は許諾が必要 |
| 旧版(2.0.0-alpha/beta)のPython API | 「営利目的の使用を禁ずる」「再配布等、著作権法で定められた範囲を超えて利用する場合は、事前に許諾を得る必要がある」 |

- **読み取れること:** 他のアプリが許諾を得た前例がある。個人が自分のPCで試すだけなら許諾が不要とも読めるが、現行版について明確な記載はなく、断定できない。
- **依頼者の調査:** 「個人のPC内での利用は自由」とのこと(出典URLは未記録)。上の「各国の法で認められた範囲」という文面とは矛盾しない。
- **方針:** 許諾が取れたら採用する第一候補。返答が来るまでは次のとおりとする。

| 行為 | 扱い |
|---|---|
| 依頼者が公式の配布物を自分のPCで使い、遅延や音質を試す | 行う |
| 依頼者のPC内だけで、本アプリの試作に組み込む | 依頼者の判断で可。推論ライブラリは依頼者が公式の場所から入手する |
| 推論ライブラリやモデルをGitHubに置く、自動ビルドに含める | **行わない**(リポジトリは公開されており、再配布になるため) |
| 組み込んだアプリを他人に渡す、公開する、販売する | **行わない**(許諾が必要) |

- 前例の許諾はbeatrice-clientだけのもので、本アプリには及ばない。

出典:
https://github.com/prj-beatrice/beatrice-vst/blob/HEAD/LICENSES_BUNDLED.txt
https://prj-beatrice.com/
https://github.com/aq2r/beatrice-client
https://huggingface.co/wok000/vcclient_model/blob/main/beatrice_v2_beta/readme.md

## 5. 外部ソフト・SDK

| 名称 | ライセンス | 商用 | 同梱 | 採否 | 原文 |
|---|---|---|---|---|---|
| VB-CABLE | 寄付制(Donationware) | 業務利用は支払いが必要 | 改変せず、条件を満たせば可。A+B、C+Dは不可 | 同梱しない。検出と案内のみ | https://vb-audio.com/Services/licensing.htm |
| ASIO SDK | 独自またはGPLv3 | 条件による | 条件による | 不採用(将来再検討) | https://github.com/audiosdk/asio |
| VST3 SDK | MIT(3.8以降) | 可 | 可 | 将来候補。商標の規則あり | https://steinbergmedia.github.io/vst3_dev_portal/pages/VST+3+Licensing/Index.html |
| Rubber Band | GPL-2.0以降または商用 | 商用契約が必要 | 同左 | 不採用 | https://breakfastquay.com/rubberband/license.html |
| JUCE | AGPLv3または商用 | 条件による | 同左 | 不採用 | https://github.com/juce-framework/JUCE/blob/HEAD/LICENSE.md |
| symphonia 0.6.1 / triple_buffer 9.0.1 | MPL-2.0 | 可 | 可 | 不採用。代わりがあるため | https://github.com/pdeljanov/Symphonia |
| webrtc-audio-processing 2.1.0 | 「non-standard」と申告 | 未確認 | 未確認 | 不採用。sonoraで代替 | https://github.com/tonarino/webrtc-audio-processing |

## 6. 素材

| 種類 | 方針 |
|---|---|
| 効果音 | 自作のみ。サウンドボードには利用者が用意した音を使う |
| 付属プリセット | 自作し、CC0-1.0で提供。既存製品の声名や設定値を写さない |
| 声モデル | 同梱しない |
| アイコン・ロゴ | 自作。他社のロゴを使わない |
| フォント | Windows付属のフォントを指定するだけで、同梱しない |
| 製品名の表示 | Discord、OBS、VB-CABLEなどは説明に必要な範囲で名称だけ使い、提携と誤解される表現を避ける |

## 7. 表示と検査の仕組み

1. 自動ビルドで全部品のライセンスを検査し、許可一覧にないものがあれば失敗させる。
2. 著作権表示の一覧を自動で作り、アプリの「情報」画面と配布物の`THIRD-PARTY-NOTICES.txt`に入れる。
3. C++部品、重み、画面側の部品は自動検査から漏れやすいため、この台帳で手動管理する。
4. 部品の追加・更新時は、この台帳を同じ変更で更新する。
5. 本アプリ自体のライセンスは未定。公開するまで「無断利用不可」とし、有償配布の道を残す。

## 8. 未解決の確認事項

| 項目 | いつまでに |
|---|---|
| Beatriceの許諾 | フェーズ5の開始前 |
| ContentVec、`hubert_base`の出所と学習データ | フェーズ5の開始前 |
| DirectML、CUDAの条件 | フェーズ5の開始前 |
| WebView2関連の同梱物 | フェーズ4 |
| 商標(名称) | 公開前 |

## 9. そのほかの出典

- ContentVec https://github.com/auspicious3000/contentvec/blob/HEAD/LICENSE 、https://huggingface.co/lengyue233/content-vec-best
- RVCのモデル置き場 https://huggingface.co/lj1995/VoiceConversionWebUI
- RMVPE https://github.com/Dream-High/RMVPE/blob/HEAD/LICENSE 、https://github.com/yxlllc/RMVPE
- M4Singer https://github.com/M4Singer/M4Singer/blob/master/dataset_license.md
- VCTK(検索の抜粋で確認) https://huggingface.co/datasets/CSTR-Edinburgh/vctk
- FCPE https://github.com/CNChTu/FCPE/blob/HEAD/LICENSE
- CREPE https://github.com/marl/crepe/blob/HEAD/LICENSE
- PESTO https://github.com/SonyCSLParis/pesto/blob/HEAD/LICENSE.md
- Seed-VC https://github.com/Plachtaa/seed-vc/blob/HEAD/LICENSE
- Rust部品の版とライセンス https://crates.io/ 、画面側の部品 https://www.npmjs.com/
