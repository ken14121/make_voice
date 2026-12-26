# フェーズ1 調査報告:既存ボイスチェンジャー11製品

- 確認日:すべて 2026-12-26
- 状態:フェーズ2へ移行済み

> **フェーズ2での更新(2026-12-26)**
> - Beatriceは「許諾が取れたら採用する第一候補」に決定。許諾を得たアプリの前例(beatrice-client)も確認した。
> - VB-CABLEの内部バッファは既定で約149ms(開発者の説明では、加わる遅延は最大約70ms)と判明。6章の計算には含まれていない。
> - RVCで使うRMVPEの重みは、学習データに非商用の素材を含むため不採用とした。
> - 詳細は`02_spec.md`と`03_licenses.md`。

## 0. 結論

1. **11製品のうち、DSPのエフェクトチェーン、AI変換、地声漏れ対策、完全オフライン、痕跡を残さない削除をまとめて備えると確認できた製品はない。** ここが自作する価値になる(提案)。
2. **依頼書の前提のうち、3点は見直しが必要。**
   - VB-CABLEは、現在の公式規約では条件付きで同梱できる(依頼書では「個別契約が必要」)。→ 5.1
   - Signalsmith Stretchは、既定設定だと処理遅延だけで120msあり、目標の50msに収まらない。設定変更か別方式が要る。→ 6.1
   - RVC方式は、公開されている既定値で計算すると150msを超えやすい。→ 6.2
3. **低遅延AIの本命候補Beatriceは、推論ライブラリが非公開で、個別の許諾なしには組み込めない。** → 5.2
4. 第一候補の技術構成(Tauri 2 + TypeScript + Rust)は妥当。VCClient v3が同じ組み合わせで公開されている。→ 7

### 情報の区別

| 印 | 意味 |
|---|---|
| 【公】 | 公式サイト・公式リポジトリの原文を直接読んだ |
| 【検】 | 検索結果の抜粋で確認した。原文全体は読めていない |
| 【推】 | 筆者の推測 |
| 未確認 | 調べたが、根拠が見つからなかった |

公表された遅延や負荷は各社の値で、測り方がそろっていない。製品同士の優劣の比較には使えない。

## 1. 製品比較

### 1.1 変換方式・機能・性能

| 製品 | 方式 | 主な機能 | 公表遅延 | CPU・GPU負荷/要件 |
|---|---|---|---|---|
| Voicemod | DSP+AI【推】(公式は「AI voices」と「standard voices」を区別[V1]) | 声200種以上、サウンドボード、VoiceLab(効果の自作)、ノイズ抑制、キー割当、直前30秒の録音【公】[V2] | アプリ:未確認。開発者向けSDKのAI変換は「~30 ms of algorithmic latency」【公】[V3](マイクから出力までの値ではない) | 最低4コア2GHz・8GB、推奨8コア3GHz・16GB。AIの声はAVX2必須【公】[V1]。SDKはCPUのみで動作【公】[V3] |
| VCClient v3 | AI(RVC v2) | モデル切替、index検索、無声音の保護、REST/WebSocket API、LAN内の端末から利用【公】[W1] | 端から端までの値:未確認。1回の変換(80ms分)は Ryzen 9 7900X で30.1ms、RX 7900 XTX で11.2ms【公】[W1] | AVX2必須、GPUは任意(DirectML)。配布物10.9MB+共用モデル約360MB【公】[W1] |
| RVC(公式WebUI) | AI(検索併用) | 学習、変換、リアルタイムGUI、モデル融合【公】[R1] | 端から端まで170ms、ASIO機器で90ms。「ハードウェアドライバに強く依存」【公】[R1] | GPU推奨の構成。CPU・AMD・Intelも可【公】[R1]。負荷の数値:未確認 |
| Beatrice 2 | AI | 声質変換、歌声対応、Voice Morphing、フォルマントシフト【公】[B1] | 約50ms(外部の録音機器で実測)【公】[B1] | CPU 1スレッドで動作。i7-1165G7でRTF<0.2が目標【公】[B2]。容量約35MB【公】[B1] |
| Seed-VC | AI(拡散モデル、学習なしで声を模倣) | ゼロショット変換、歌声変換、追加学習【公】[S1] | 430ms(RTX 3060 Laptop)【公】[S1] | GPUの使用を強く推奨【公】[S1] |
| Voidol3R | DSP(SYNTH)+統計的AI+RVC | 3方式、AIとSYNTHの連結、ノイズゲート、プリセット【公】[D1][D2] | SYNTHは約40ms【公】[D1]。AIモードはASIO使用時70ms以内【検】[D3]。RVCモード:未確認 | RVCモードは規定以上のNVIDIA製GPUが必須。本体はGPUなしで可【公】[D2] |
| 恋声 | DSP(TD-PSOLA/Phase Vocoder) | ピッチとフォルマントの独立調整、WAV/MP3変換、和音、一括処理【公】[K1] | 従来0.8秒、設定「小」で0.4秒【公】[K1] | SSE2対応CPU【公】[K2] |
| MorphVOX Pro | DSP【推】 | 声の学習、背景音、効果音、前後EQ、ノイズ低減、ファイル変換【公】[M1] | 未確認 | Pentium 4 1.0GHz、RAM 2GB【公】[M2] |
| Clownfish | DSP(VCClient連携でAIも可) | 声14種前後、音楽・効果音再生、VST、読み上げ、外部制御【公】[C1] | 未確認 | 未確認 |
| Voice.ai | AI | 利用者投稿の声、声の複製、録音変換【公】[A1] | 未確認 | ライブ変換はGPUが必要。GTX 980、RX 580などで動作確認済み【検】[A3] |
| EaseUS VoiceWave | AI+効果 | 声、サウンドボード、ファイル変換、声の複製【検】[E1] | 未確認 | i3以上2GHz、RAM 4GB、VRAM 2GB、空き7GB【検】[E1] |

### 1.2 仮想マイク・OS・料金・ライセンス

| 製品 | 仮想マイクの実現方法 | 対応OS | 料金 | ライセンス・利用条件 |
|---|---|---|---|---|
| Voicemod | 専用の仮想オーディオドライバー【公】[V4] | Win10(1607以降)/11 64bit、macOS 13以降【公】[V1] | 無料版とPRO(定期契約・買い切り)【公】[V5]。価格は地域ごとにアプリ内で表示【公】[V6]。金額は未確認 | 独自規約。コンテンツは個人・非商用(配信者の収益化は例外)【公】[V5]。サインインとネット接続が必要【公】[V1] |
| VCClient v3 | 持たない。別途の仮想デバイスへ出力【公】[W1] | Win10/11、macOS 14以降、Linux【公】[W1] | 無料 | MIT【公】[W2]。声モデルは作者ごとの規約 |
| RVC | 持たない【推】 | Windows、Linux【公】[R1] | 無料 | コードはMIT【公】[R2]。重みは5.3 |
| Beatrice 2 | 持たない。VSTホストが必要【公】[B1] | Win10/11、macOS(ARM64、検証は不十分)【公】[B1] | 無料【公】[B1] | VSTのコードはMIT、推論ライブラリは非公開【公】[B3][B4] |
| Seed-VC | 持たない。VB-CABLEを案内【公】[S1] | Windows、macOS、Linux【公】[S1] | 無料 | GPL-3.0【公】[S2]。モデルもGPL-3.0表記【公】[S3] |
| Voidol3R | 未確認 | Windows(Win10対応は終了)。macOSはVoidol3【公】[D1] | 月額2,200円【公】[D4]。買い切りは発売時29,700円【検】[D5](現在価格は未確認) | 個人向け。商用は別契約【公】[D1] |
| 恋声 | 持たない【推】(公式の説明はスピーカー出力とWAV保存) | Vista/7/8/10【公】[K2]。11は未確認 | 無料【公】[K2] | フリーウェア、転載不可【公】[K2]。商用可否は未確認 |
| MorphVOX Pro | 専用の仮想ドライバー「Screaming Bee Audio」【公】[M3] | 文書上はWindows 7/10【公】[M2]。Mac版は別製品 | 定価39.99ドル、確認日の表示価格19.99ドル【公】[M1]。買い切り、返金不可【公】[M4] | 独自。使用許諾の詳細は未確認 |
| Clownfish | 仮想マイクを使わず、録音デバイスに直接組み込む【公】[C1]。「オーディオ拡張機能」を有効にする必要があり、WindowsのAPOを使う方式とみられる【推】 | 案内ページはVista〜11、配布ページは10/11【公】[C1][C2] | 無料 | MITと同じ文面の許諾文を掲載【公】[C1]。ソースの公開は未確認 |
| Voice.ai | 専用の仮想ケーブル。Windows 10.0.19041以降【検】[A3] | Windows、Mac【公】[A1] | 「completely free」と表示【公】[A1]。クレジット制あり【公】[A4] | 個人・非商用のみ【公】[A2] |
| EaseUS VoiceWave | 仮想オーディオドライバー【検】[E2] | Win10/11 64bit【検】[E1] | 月14.95/年29.95/永続39.95ドル【検】[E1]。別ページは異なる金額で、変動がある | 独自。詳細は未確認 |

**Voice.aiの規約で注意すべき点**【公】[A2]
- 利用により、手元のハードウェアをモデル学習・計算・ネットワーク運用に使うことへ同意したことになる(無効化は可能)。
- 入力した声に対し、永続的で取り消せない利用権を同社に与える。

本アプリの「すべてローカルで完結」は、この点で明確な違いになる。

## 2. 利用者の不満

レビューやIssueは個人の体験で、発生率は分からない。多くは旧版への投稿なので、**現行版にも残る問題とは限らない**。

| # | 不満 | 根拠 | 対応する機能 |
|---|---|---|---|
| 1 | 削除後にマイクが使えない、仮想デバイスが残る | Voicemod公式に「削除後のマイクの問題」の案内がある【公】[V7]。Voice.aiではドライバーの残留報告【検】[U1] | 既定デバイスを変更しない。削除時の復元と残留物の検査 |
| 2 | 使っていないのにCPU・GPUを消費する | Voice.aiのレビュー【検】[U1] | 停止中は推論しない。使用量を表示 |
| 3 | ログインや契約確認の失敗で使えない | Voicemodのレビュー【検】[U2] | アカウント不要、オフラインで起動 |
| 4 | 使ううちに遅延が増える | VCClient旧版 #1495、#1587【検】[U3][U4] | 遅延の常時監視と自動補正 |
| 5 | サンプルレートの不一致で雑音や速度の異常が出る | VCClient旧版 #1439、#1058【検】[U5][U6]。Voicemod公式も48kHzを推奨【公】[V8] | 自動検出と変換、対処の提示 |
| 6 | 仮想ケーブルの導入が別に必要で、相性もある | VCClient #646(開発予定なしとの回答)、#1652【検】[U7][U8] | 導入案内と接続診断 |
| 7 | 途切れる直前の音が繰り返される | VCClient #1652【検】[U8] | 出力が途絶えたら確実に無音にする |
| 8 | 価格のわりに声が少なく、追加購入が多い | MorphVOXのSteamレビュー【検】[U9] | 声の編集を最初から全開放 |
| 9 | 音が途切れる、PCが重い | MorphVOX Pro 4、Voicemodのレビュー【検】[U2][U9] | 負荷に応じた自動切替 |
| 10 | 仮想ドライバーがアンチチートと衝突する | Voicemod公式がVanguardでの事例を案内【公】[V9] | 自作ドライバーを避け、他プロセスへ注入しない |

**確認できなかったこと**
- 「変換が落ちて地声が流れた」という具体的な報告は見つからなかった。地声漏れ防止は、**実例に基づく要望ではなく予防策**として扱う。
- 笑い声・息の破綻も、直接の不満は見つからなかった。ただしRVC系には、無声子音と息の乱れを抑える「保護」設定があり、課題としては認識されている【公】[W1]。
- Voidol、恋声、Beatrice、VoiceWaveについて、信頼できる不満の情報は得られなかった。Trustpilotの「VoiceWave」は別会社(voicewave.ai)が混ざるため、使っていない。

### 情報源の偏り

EaseUS、VoxBooster、Dubbing AIなどのブログは競合製品を自ら販売しており、**宣伝の可能性がある**。遅延やCPU使用率の比較値が多く見つかったが、本書では採用していない。

## 3. 機能の分類

| 分類 | 機能 | 理由 |
|---|---|---|
| **必須** | ピッチ・フォルマントの独立調整 | 恋声、Voidolの中核機能。GPUなしで動く基本機能になる |
| | EQ、コンプ、リミッター、ノイズゲート、ノイズ抑制 | 変換品質は入力の質に左右される |
| | チェーン編集、プリセット保存 | Voicemodでは効果の自作が有料。不満8の解決にもなる |
| | 仮想マイクの検出・案内・接続診断 | 導入時の最大のつまずき(不満5、6) |
| | ホットキー(切替、ミュート、押している間だけ変換) | ゲーム中の操作に欠かせない |
| | モニタリング、ON/OFF比較 | 自分の声の確認に必要 |
| | 地声漏れ防止、緊急ミュート | 予防策だが、起きたときの害が大きい |
| | 機器の抜き差し・設定変更からの復帰 | 長時間の配信と通話で必要 |
| | 遅延の表示 | 不満4、5の切り分けに必要 |
| | 痕跡を残さない削除 | 不満1 |
| **あると良い** | AI声質変換 | 価値は高いが、遅延とライセンスの課題が大きい。MVPでは差し込み口だけ用意し、フェーズ5で実装する案を推奨 |
| | サウンドボード、録音、ファイル一括変換 | 需要はあるが、通話の成立には不要 |
| | リバーブ、ディレイ、ロボット声、ラジオ声 | 実装は軽い。一部をMVPに含めてもよい |
| | アプリ別プロファイル、トレイ常駐 | 使い勝手の向上 |
| | ローカルAPI | Voicemodも接続時にキーを要求する【公】[V10]。Clownfishの制御には認証の記載がない【公】[C1]。本アプリは認証必須とする |
| | VST3プラグインの読み込み | SDKはMITになった(5.4)。他社プラグインのクラッシュ対策として別プロセス化が必要【推】 |
| | エコー対策 | 通話アプリ側の機能と二重になりやすい。初期値はOFFを推奨 |
| **不要** | クラウド保存、アカウント、声の投稿サイト | 「ローカル完結」に反し、権利侵害の温床にもなる |
| | 録音デバイスへの直接組み込み(APO方式) | OSの深い部分を変更し、復元が難しい【推】 |
| | 自作の仮想マイクドライバー | 費用と手続きが重い(5.5)。MVPの対象外 |
| | 有名人の声の収録、短い音声からの声の複製 | なりすましの危険がある |
| | 読み上げ、AIアシスタント | 目的から外れる |

## 4. 追加する独自機能の案

依頼書の10項目に加え、2章の不満から次を提案する。詳しい受け入れ条件はフェーズ2で決める。

| 案 | 解決する課題 | 実現方法 | 難易度 | 優先度 |
|---|---|---|---|---|
| A. 地声の直通検出 | 通話アプリが本物のマイクを選んだままだと、何をしても地声が流れる | 物理マイクの利用中アプリを、Windowsの音声セッション情報で調べて警告する(可否はフェーズ3で検証) | 中 | 高 |
| B. 接続ドクター | 不満5、6 | 仮想ケーブルの有無、形式、既定デバイス、音が届いているかを順に検査し、直し方を示す | 中 | 高 |
| C. 遅延の増加の自動補正 | 不満4 | 入出力の時計のずれを測り、微小なリサンプリングで打ち消す | 高 | 高 |
| D. 古い音の再送防止 | 不満7 | 音声ブロックに通し番号を付け、期限切れなら短くフェードして無音にする | 低 | 高 |
| E. 待機中の負荷ゼロ化 | 不満2 | 無音・ミュート中は推論を止め、停止中はGPUメモリも解放する | 中 | 中 |
| F. 変更内容の事前表示 | 不満1 | 導入前に「追加・変更するもの」を一覧で示し、記録を削除時の復元に使う | 中 | 高 |
| G. 通信ゼロの確認画面 | 不満3、音声送信への不安 | 音声エンジンに通信機能を持たせず、更新確認などの通信は初期値OFFで履歴を表示 | 低 | 中 |

**両立に注意が要る点:** 依頼書の「1. 失敗時は無音」と「4. 失敗時は軽い方式へ切替」は競合し得る。切替先も必ず変換後の声とし、それも間に合わなければ無音にする。未変換の声を流す経路は作らない。

## 5. ライセンスと配布条件

正式な採否表はフェーズ2の`docs/03_licenses.md`で作る。ここでは設計に影響する結果だけを示す。

### 5.1 VB-CABLE:依頼書の前提と異なる

公式の配布条件【公】[L1]の要点:

- VB-CABLEのパッケージを**改変せず**、無料・商用アプリと一緒に配布してよい。インストーラーからの自動導入も可。
- 条件は、利用者がVB-Audioの製品だと分かり、寄付や購入の機会があること。入手元(www.vb-cable.com)と寄付制であることを明記する。
- 企業・団体などで配る場合は、配布者がライセンスを購入する(100本で単価3.61ユーロ)。
- VB-CABLE A+B、C+Dは同梱できない。

**提案:** MVPは依頼書どおり同梱しない。公式ページも、利用者に直接導入してもらう方法を「最も簡単で無料」としている。公開する段階で、同梱を選択肢に戻す。同梱する場合は、事前にVB-Audioへ書面で確認する。

### 5.2 Beatrice:許諾なしでは組み込めない

| 対象 | 条件 |
|---|---|
| VSTのソースコード | MIT【公】[B3] |
| 推論ライブラリ | 非公開。「個別の許諾を得た場合を除き、各国の法で認められた範囲を超えてこれを利用することはできません」【公】[B4] |
| 学習ツール | MIT【公】[B2] |
| 公式モデル | 変換目的のみ無償で利用可。ファイルの再配布は不可。声ごとに禁止事項あり【公】[B5] |

公式Q&Aは「モデル構造は公開しており、変換ソフトは誰でも作れる。公式推論ライブラリを使う場合は問い合わせを」としている【公】[B1]。取れる道は次の3つ。

1. Project Beatriceに許諾を問い合わせる(**推奨**。費用がかからず、早く動ける)
2. MITの学習ツールで公開されている構造から、推論部分を自作する(難易度は高い)
3. 使わない

### 5.3 RVCとSeed-VC

- **RVC:** コードはMIT【公】[R2]。配布元のモデル置き場もMIT表記【公】[R3]。ただし、同梱の各重みの出所と権利が個別に示されているかは未確認。
  - ContentVecのコードはMIT【公】[R4]、RMVPEの元コードはApache-2.0【公】[R5]。
  - RVCで使うRMVPEの重みは別の開発者が学習したもの【公】[R1]で、**重みのライセンスは未確認**。確認できるまで採用しない。
- **Seed-VC:** コード・モデルともGPL-3.0。組み込むとアプリ全体の公開条件に影響する。430msの遅延も目標に合わないため、**不採用を推奨**。

### 5.4 その他

| 対象 | 確認結果 | 方針案 |
|---|---|---|
| ASIO SDK | 独自ライセンスかGPLv3の選択制【公】[L2] | MVPはWASAPIのみ |
| VST3 SDK | 3.8以降はMIT【公】[L3]。「VST」の名称・ロゴには商標の規則がある | 将来候補 |
| Rubber Band | GPL(v2以降)または商用ライセンス【公】[L4] | 不採用 |
| Signalsmith Stretch | MIT【公】[L5] | 候補(6.1の条件付き) |

### 5.5 自作の仮想マイクドライバー

- Windows 10(1607)以降、新しいカーネルドライバーはMicrosoftの署名がないと読み込まれない【公】[L6]。
- 開発者登録には、EV証明書、Microsoft Entra IDの管理者アカウント、契約権限を持つ担当者が必要【公】[L7]。**個人で登録できるかは未確認**。
- 一般配布用は、HLK(互換性テスト)の結果を提出するのが正式な手順。テスト不要の簡易署名(attestation)は、公式文書では試験用途の位置づけ【公】[L6][L8]。
- 費用:EV証明書は年287ドル〜(再販業者の表示)【検】[L9]。Sectigoの通常版は5年契約で年536.25ドルからで、EV版はさらに高い【検】[L10]。ほかにテスト用PCと作業時間がかかる。

**提案:** 依頼書どおりMVPの対象外とする。

## 6. 遅延目標の実現性

WASAPI共有モードでは、既定で入出力それぞれ10msのバッファを使う。対応ドライバーなら短縮できる【公】[L11]。

### 6.1 DSP 50ms:条件付きで可能

Signalsmith Stretchの遅延を、使い捨ての検証プログラムで調べた(製品コードではない)。

| 設定 | ライブラリが報告する遅延 | 10ms分の処理時間(平均/最大) |
|---|---:|---:|
| 既定(presetDefault) | **120ms** | 0.13 / 0.50ms |
| 軽量(presetCheaper) | **140ms** | 0.09 / 0.43ms |
| ブロック40ms・間隔10ms | 40ms | 0.12 / 0.35ms |
| ブロック30ms・間隔7.5ms | 30ms | 0.13 / 0.23ms |

- 条件:Linuxの仮想環境、Xeon 2.1GHz(4コア割当)、g++ -O2、48kHzモノラル、10ms単位×2,000回、合成音、v1.3.2(コミット88061fd)
- **Windowsでの性能と音質は未検証。** 音声機器を含む遅延でもない。

入出力バッファ計20msにブロック30msを足すと、それだけで50msになる。仮想ケーブルの遅延(未確認)も加わる。ブロックを短くすると、低い声の品質が落ちるおそれがある【推】。

**提案:** フェーズ3で次の2方式を聴き比べ、遅延と一緒に測って決める。
- Signalsmith Stretchの短いブロック設定
- 声に特化したTD-PSOLA方式の自作(恋声の作者も、1人の声にはこの方式が優れるとしている【公】[K1])

### 6.2 AI 150ms:方式しだい

VCClient v3の公表値と既定設定から計算した(機器のバッファは含まない)。

| 構成 | 待ち(最大) | 変換 | つなぎ目の保留 | 周波数変換 | 合計(最大) |
|---|---:|---:|---:|---:|---:|
| Ryzen 9 7900X(CPU) | 80 | 30.1 | 60 | 3 | **約173ms** |
| RX 7900 XTX(GPU) | 80 | 11.2 | 60 | 3 | **約154ms** |

高性能PCでも既定値では超える。チャンクを短くすれば縮まるが、負荷が上がり音も不安定になりやすい。一般的なCPUではさらに厳しい【推】。Beatriceの約50msは十分に収まるが、5.2の許諾が必要。

**提案:** 「AI 150ms」は、対象のPC構成と方式を決めたうえで、フェーズ3の実測後に確定する。GPUなしPCの保証範囲はDSPまでとする。

## 7. 技術構成への示唆

- VCClient v3は、Rust、Tauri、TypeScriptに、C++の自作推論エンジンを組み合わせ、配布物を10.9MBに抑えている【公】[W1]。第一候補の構成が成り立つ実例といえる。
- 同エンジンはMITなので、ONNX Runtimeの代替としてフェーズ3で比較する価値がある。使う場合は、含まれる部品ごとにライセンスを確認する。
- 既存製品のコード、UIデザイン、名称、音声、ロゴは流用しない。

構成の比較表は、フェーズ2の仕様書に載せる。

## 8. 依頼書の要件で調整が必要な点

| 要件 | 問題 | 代案 |
|---|---|---|
| `.pth`を直接読み込まない | VCClient v3も`.pth`を登録する方式で、流通するRVCモデルの多くは`.pth`とみられる【推】。禁止だけでは使えるモデルが少ない | 本体は安全な形式だけを読む。変換専用の小さなツールを別プロセス・権限制限付きで用意し、コードを実行せず数値だけを取り出す |
| フェーズ3で遅延を実測 | この開発環境はLinuxで、Windowsの音声機器がない | ビルドまではここで行い、測定は利用者のWindows PCで行う |
| クラッシュ時に無音 | アプリごと落ちた場合、アプリ自身は無音にできない | 地声を仮想ケーブルへ流す経路を作らないことで、供給が止まれば無音になる構造にする。実際の動作はフェーズ3で強制終了して確認する |

名称の候補3つは、商標と既存アプリ名の重複を調べたうえで、フェーズ2で出す。

## 9. 確認したいこと

答えによって設計が変わるものだけに絞った。

1. **測定と主な利用に使うWindows PCの構成は?**(CPU、GPU、メモリ、Windowsの版、マイク)
   推奨:普段の通話・配信に使うPCを基準機にする。
2. **MVPの範囲は、DSPのみでよいか?**
   推奨:はい。AIは差し込み口だけ設計し、フェーズ5で実装する。フェーズ3では、AIの遅延だけ先に測る。
3. **Beatriceへ許諾を問い合わせるか?**
   推奨:はい。文面はこちらで用意し、送信は依頼者が行う。返答がなくてもMVPには影響しない。
4. **`.pth`の変換を、隔離した別ツールで行う案でよいか?**
   推奨:はい。

## 10. 調査の限界

- EaseUSの公式サイト(voicechanger.easeus.com)は、環境の通信制限で直接読めず、検索の抜粋に頼った。
- SteamレビューのAPI取得と、Redditの検索はできなかった。Steamは検索の抜粋で確認した。
- GitHubのIssueは検索の抜粋で確認した。最新の対応状況は見ていない。
- Voidolの動作環境ガイドは、本文から必要な情報を取り出せなかった。
- どの製品も実機では動かしていない。

## 出典(確認日:すべて 2026-12-26)

**Voicemod**
- [V1] システム要件 https://support.voicemod.net/hc/en-us/articles/5641794328594-Voicemod-s-system-requirements-Windows-macOS
- [V2] 公式サイト https://www.voicemod.net/
- [V3] 開発者向けページ https://www.voicemod.net/en/developers/
- [V4] ドライバーの手動導入 https://support.voicemod.net/hc/en-us/articles/20083108318098-How-to-install-Voicemod-Driver-manually
- [V5] 利用規約 https://www.voicemod.net/en/terms-of-use/
- [V6] PROの購入方法 https://support.voicemod.net/hc/en-us/articles/360013354920-How-to-purchase-Voicemod-PRO
- [V7] 削除後のマイクの問題 https://support.voicemod.net/hc/en-us/articles/360013436719-Experiencing-microphone-issues-after-uninstalling-Voicemod
- [V8] サンプルレートの変更 https://support.voicemod.net/hc/en-us/articles/360013422579-How-to-change-the-microphone-sample-rate
- [V9] 仮想デバイスの警告(Vanguard) https://support.voicemod.net/hc/en-us/articles/5008599085586-Voicemod-Virtual-Audio-Device-warning
- [V10] Control API https://control-api.voicemod.net/getting-started/

**VCClient / RVC / Beatrice / Seed-VC**
- [W1] VCClient README https://github.com/w-okada/voice-changer
- [W2] VCClient LICENSE https://github.com/w-okada/voice-changer/blob/HEAD/LICENSE
- [R1] RVC README https://github.com/RVC-Project/Retrieval-based-Voice-Conversion-WebUI
- [R2] RVC LICENSE https://github.com/RVC-Project/Retrieval-based-Voice-Conversion-WebUI/blob/HEAD/LICENSE
- [R3] RVCのモデル置き場 https://huggingface.co/lj1995/VoiceConversionWebUI
- [R4] ContentVec https://github.com/auspicious3000/contentvec/blob/HEAD/LICENSE
- [R5] RMVPE https://github.com/Dream-High/RMVPE/blob/HEAD/LICENSE
- [B1] Beatrice公式サイト https://prj-beatrice.com/
- [B2] Beatrice Trainer https://huggingface.co/fierce-cats/beatrice-trainer
- [B3] Beatrice VST LICENSE https://github.com/prj-beatrice/beatrice-vst/blob/HEAD/LICENSE.txt
- [B4] 同梱物のライセンス https://github.com/prj-beatrice/beatrice-vst/blob/HEAD/LICENSES_BUNDLED.txt
- [B5] 公式モデル1 利用規約 https://prj-beatrice.com/2.0.0-rc.0-official-model-1-terms.html
- [S1] Seed-VC README https://github.com/Plachtaa/seed-vc
- [S2] Seed-VC LICENSE https://github.com/Plachtaa/seed-vc/blob/HEAD/LICENSE
- [S3] Seed-VCのモデル https://huggingface.co/Plachta/Seed-VC

**Voidol / 恋声 / MorphVOX / Clownfish**
- [D1] Voidol3 https://crimsontech.jp/apps/voidol3/
- [D2] Voidol3R https://crimsontech.jp/apps/voidol3r/
- [D3] 販売ページ(楽天) https://books.rakuten.co.jp/rd/803134531/
- [D4] Voidol UNLIMITED https://crimsontech.jp/apps/voidol_unlimited/
- [D5] 報道(PC Watch) https://pc.watch.impress.co.jp/docs/news/1529792.html
- [K1] 恋声 https://koigoemoe.g2.xrea.com/koigoe/koigoe.html
- [K2] 恋声の説明文 https://koigoemoe.g2.xrea.com/koigoe/help/koigoe1.html
- [M1] MorphVOX Pro https://screamingbee.com/morphvox-voice-changer
- [M2] 導入ガイド https://screamingbee.com/docs/morphvoxpro5/morphdocgettingstarted
- [M3] FAQ https://screamingbee.com/Docs/MorphVOXPro5/Faq
- [M4] 販売規約 https://screamingbee.com/Home/StorePolicy
- [C1] Clownfish https://clownfish-translator.com/voicechanger/
- [C2] 配布ページ https://clownfish-translator.com/voicechanger/download.html

**Voice.ai / EaseUS VoiceWave**
- [A1] Voice.ai https://voice.ai/ai-voice-changer
- [A2] 利用規約 https://voice.ai/tos
- [A3] 動作要件 https://support.voice.ai/hc/en-us/articles/8296130724637-What-are-the-minimum-system-requirements-for-the-Desktop-App
- [A4] FAQ https://voice.ai/faq
- [E1] VoiceWave購入ページ https://voicechanger.easeus.com/buy.html
- [E2] VoiceWave紹介記事(自社記事) https://voicechanger.easeus.com/voice-changer-tips/voicewave-review.html

**利用者の声**
- [U1] Voice.ai Trustpilot https://www.trustpilot.com/review/voice.ai
- [U2] Voicemod Trustpilot https://uk.trustpilot.com/review/voicemod.net?page=5
- [U3] https://github.com/w-okada/voice-changer/issues/1495
- [U4] https://github.com/w-okada/voice-changer/issues/1587
- [U5] https://github.com/w-okada/voice-changer/issues/1439
- [U6] https://github.com/w-okada/voice-changer/issues/1058
- [U7] https://github.com/w-okada/voice-changer/issues/646
- [U8] https://github.com/w-okada/voice-changer/issues/1652
- [U9] MorphVOX Steamレビュー https://steamcommunity.com/app/269470/reviews/?browsefilter=toprated 、https://steamcommunity.com/app/1529570/reviews/?browsefilter=toprated

**ライセンス・Windows**
- [L1] VB-Audio ライセンス https://vb-audio.com/Services/licensing.htm
- [L2] ASIO SDK https://github.com/audiosdk/asio
- [L3] VST 3 ライセンス https://steinbergmedia.github.io/vst3_dev_portal/pages/VST+3+Licensing/Index.html
- [L4] Rubber Band https://breakfastquay.com/rubberband/license.html
- [L5] Signalsmith Stretch https://github.com/Signalsmith-Audio/signalsmith-stretch
- [L6] ドライバー署名ポリシー https://learn.microsoft.com/en-us/windows-hardware/drivers/install/kernel-mode-code-signing-policy--windows-vista-and-later-
- [L7] 開発者登録 https://learn.microsoft.com/en-us/windows-hardware/drivers/dashboard/hardware-program-register
- [L8] attestation署名 https://learn.microsoft.com/en-us/windows-hardware/drivers/dashboard/code-signing-attestation
- [L9] SSL Dragon(再販業者) https://www.ssldragon.com/ssl-certificates/code-signing/
- [L10] Sectigo https://sectigo.com/ssl-certificates-tls/code-signing
- [L11] 低遅延オーディオ https://learn.microsoft.com/en-us/windows-hardware/drivers/audio/low-latency-audio
