Voxloom 技術検証プログラム(フェーズ3)

これは製品ではなく、遅延と動作を測るためのプログラムです。
・インターネットには接続しません。
・自動測定では、マイクの音を合成音に置き換えます。声は録音しません。
・声を録音するのは 4_listen だけです。listen フォルダに保存し、送信しません。
・既定の音声機器などのWindowsの設定は変更しません。
・署名がないため、起動時に警告が出ることがあります。

■ 準備
1. VB-CABLE を公式サイト https://vb-audio.com/Cable/ から入れて、再起動する。
   (Voxloomの部品ではなく、VB-Audio社の寄付制ソフトです)
2. 既定のスピーカーとマイクが「CABLE」に変わっていたら、元に戻す。
3. マイクのミュートを解除する。
4. Discordなど、マイクを使うアプリを終了する。

■ 順番(ダブルクリックで実行)
1_check.bat         機器の確認(数秒)
2_auto_default.bat  自動測定・VB-CABLEの既定設定(約7分)
   ここで VB-CABLE のコントロールパネル(VBCABLE_ControlPanel.exe)を管理者として開き、
   Latency を 1536 に変える。元の値(7168)は控えておく。
3_auto_1536.bat     自動測定・1536設定(約7分)
4_listen.bat        自分の声で聴き比べ(約1分)
5_live.bat          通話アプリで試す(入力を CABLE Output にする)
6_hotkey.bat        ゲームを前面にして、ホットキーが効くか試す
7_beatrice.bat      任意:beatrice-client などの遅延を測る

■ 結果
result-default.md と result-1536.md の内容を貼り付けて送ってください。
聴き比べは「high は B>A>C」のように順位を教えてください。
結果には、CPU名、Windowsの版、音声機器の名前が含まれます。

■ やめるとき
フォルダを削除するだけです。VB-CABLEのLatencyを変えた場合は 7168 に戻してください。
