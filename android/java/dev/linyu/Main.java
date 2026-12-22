package dev.linyu;
import android.app.*;
import android.content.*;
import android.content.res.ColorStateList;
import android.database.Cursor;
import android.graphics.Typeface;
import android.graphics.drawable.*;
import android.net.Uri;
import android.net.wifi.WifiManager;
import android.os.*;
import android.provider.*;
import android.text.*;
import android.view.*;
import android.widget.*;
import java.io.*;
import java.util.*;
import org.json.*;
public class Main extends Activity {
  static { System.loadLibrary("linyu_mobile"); }
  static native String call(String arg);
  static final int ink = 0xff0f172a, muted = 0xff64748b, teal = 0xff0a7aff,
                   milk = 0xffeef5ff, pale = 0xffdbeeff,
                   glassFill = 0xdcffffff, glassStroke = 0xf5ffffff;
  static final int[][] avatarPalette = {
      {0xffdbeeff, 0xff0a66d6}, {0xffd8f3ff, 0xff0284c7},
      {0xffe5e3ff, 0xff4f46e5}, {0xffdcf5f2, 0xff0f766e},
      {0xffe6ecff, 0xff2563eb},
  };
  static final int MATCH = -1, WRAP = -2;
  LinearLayout root, body, bar;
  ScrollView scroll;
  EditText input;
  Handler timer = new Handler(Looper.getMainLooper());
  JSONObject state = new JSONObject();
  String tab = "会话", id = "", title = "", query = "", last = "",
         offerChat = "", lastError = "";
  long lastNetworkNotice = -60000;
  int pg = 0;
  boolean ready, active;
  HashMap<String, String> drafts = new HashMap<>();
  WifiManager.MulticastLock wifi;
  JSONObject request(String cmd, Object... items) throws Exception {
    JSONObject q = new JSONObject().put("cmd", cmd);
    for (int i = 0; i < items.length; i += 2)
      q.put((String)items[i], items[i + 1]);
    JSONObject r = new JSONObject(call(q.toString()));
    if (r.has("error"))
      throw new IOException(r.getString("error"));
    return r;
  }
  JSONObject action(String cmd, Object... items) {
    try {
      return request(cmd, items);
    } catch (Exception e) {
      toast(e.getMessage());
      return null;
    }
  }
  void toast(String s) { Toast.makeText(this, s, Toast.LENGTH_LONG).show(); }
  int dp(float n) {
    return Math.round(n * getResources().getDisplayMetrics().density);
  }
  LinearLayout.LayoutParams lp(int w, int h) {
    return new LinearLayout.LayoutParams(w < 0 ? w : dp(w), h < 0 ? h : dp(h));
  }
  void add(LinearLayout p, View v, int w, int h) { p.addView(v, lp(w, h)); }
  void stretch(LinearLayout p, View v) {
    boolean col = p.getOrientation() == 1;
    p.addView(
        v, new LinearLayout.LayoutParams(col ? MATCH : 0, col ? 0 : WRAP, 1));
  }
  LinearLayout box(boolean vertical) {
    LinearLayout l = new LinearLayout(this);
    l.setOrientation(vertical ? 1 : 0);
    if (!vertical)
      l.setGravity(Gravity.CENTER_VERTICAL);
    return l;
  }
  void pad(View v, int x, int y) { v.setPadding(dp(x), dp(y), dp(x), dp(y)); }
  boolean isDark() { return getPreferences(0).getBoolean("dark", false); }
  int inkC() { return isDark() ? 0xfff1f5f9 : ink; }
  int mutedC() { return isDark() ? 0xff94a3b8 : muted; }
  int glassFillC() { return isDark() ? 0xc416243d : glassFill; }
  int glassStrokeC() { return isDark() ? 0x38b4d7ff : glassStroke; }
  void applyRootTheme() {
    boolean d = isDark();
    getWindow().setStatusBarColor(d ? 0xff0d1729 : 0xffd7ebff);
    getWindow().setNavigationBarColor(d ? 0xff0e192e : milk);
    getWindow().getDecorView().setSystemUiVisibility(
        d ? 0
          : (View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR |
             (Build.VERSION.SDK_INT >= 26
                  ? View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR
                  : 0)));
    if (root != null)
      root.setBackground(new GradientDrawable(
          GradientDrawable.Orientation.TL_BR,
          d ? new int[] {0xff0c1528, 0xff132240, 0xff1a1d3d}
            : new int[] {0xffd7ebff, 0xfff2f7ff, 0xffe4e2ff}));
  }
  GradientDrawable bg(int col, int rad) {
    GradientDrawable b = new GradientDrawable();
    b.setColor(col);
    b.setCornerRadius(dp(rad));
    return b;
  }
  GradientDrawable glass(int fill, int stroke, int rad) {
    GradientDrawable b = bg(fill, rad);
    b.setStroke(dp(1), stroke);
    return b;
  }
  GradientDrawable mineBubble() {
    GradientDrawable b = new GradientDrawable(
        GradientDrawable.Orientation.TL_BR,
        new int[] {0xff1c8cff, 0xff0068f5});
    b.setCornerRadius(dp(18));
    b.setStroke(dp(1), 0x45ffffff);
    return b;
  }
  TextView text(String s, int size, int col, boolean bold) {
    TextView v = new TextView(this);
    v.setText(s);
    v.setTextSize(size);
    v.setTextColor(col);
    if (bold)
      v.setTypeface(Typeface.DEFAULT, Typeface.BOLD);
    return v;
  }
  void one(TextView v) {
    v.setSingleLine();
    v.setEllipsize(TextUtils.TruncateAt.END);
  }
  ImageButton icon(String name, String label, Runnable cb) {
    ImageButton b = new ImageButton(this);
    b.setImageResource(res(name));
    b.setColorFilter(teal);
    b.setBackground(new RippleDrawable(ColorStateList.valueOf(0x260a7aff),
                                       glass(isDark() ? 0xa016243d : 0xb8ffffff,
                                             glassStrokeC(), 14),
                                       null));
    pad(b, 10, 10);
    b.setContentDescription(label);
    if (Build.VERSION.SDK_INT >= 26)
      b.setTooltipText(label);
    b.setOnClickListener(v -> cb.run());
    return b;
  }
  int res(String n) {
    return getResources().getIdentifier(n, "drawable", getPackageName());
  }
  void gap(LinearLayout l, int n) { add(l, new View(this), n, n); }
  void click(View v, Runnable f) { v.setOnClickListener(w -> f.run()); }
  EditText field(String hint, String value) {
    EditText e = new EditText(this);
    e.setTextSize(15);
    e.setSingleLine();
    e.setTextColor(inkC());
    e.setHintTextColor(mutedC());
    e.setHint(hint);
    e.setText(value);
    pad(e, 14, 8);
    e.setBackground(glass(isDark() ? 0xc816243d : 0xe2ffffff, glassStrokeC(), 16));
    return e;
  }
  public void onCreate(Bundle s) {
    super.onCreate(s);
    root = box(true);
    applyRootTheme();
    setContentView(root);
    if (Build.VERSION.SDK_INT >= 30) {
      getWindow().setDecorFitsSystemWindows(false);
      root.setOnApplyWindowInsetsListener((v, in) -> {
        android.graphics.Insets i = in.getInsets(
            WindowInsets.Type.systemBars() | WindowInsets.Type.ime());
        root.setPadding(i.left, i.top, i.right, i.bottom);
        return in;
      });
    }
    if (s != null) {
      id = s.getString("id", "");
      title = s.getString("title", "");
      offerChat = s.getString("offer", "");
      tab = s.getString("tab", "会话");
      drafts.put(id, s.getString("draft", ""));
    }
    ready = action("init", "path", getFilesDir().getAbsolutePath(), "name",
                   Build.MODEL) != null;
    openIntent(getIntent());
    if (Build.VERSION.SDK_INT >= 33 &&
        checkSelfPermission(android.Manifest.permission.POST_NOTIFICATIONS) !=
            android.content.pm.PackageManager.PERMISSION_GRANTED &&
        !getPreferences(0).getBoolean("notificationAsked", false)) {
      getPreferences(0).edit().putBoolean("notificationAsked", true).apply();
      requestPermissions(
          new String[] {android.Manifest.permission.POST_NOTIFICATIONS}, 11);
    }
    shell();
  }
  protected void onSaveInstanceState(Bundle s) {
    super.onSaveInstanceState(s);
    s.putString("id", id);
    s.putString("title", title);
    s.putString("tab", tab);
    s.putString("offer", offerChat);
    s.putString("draft", input == null ? "" : input.getText().toString());
  }
  protected void onResume() {
    super.onResume();
    active = true;
    if (ready) {
      Intent svc = new Intent(this, LanService.class);
      if (Build.VERSION.SDK_INT >= 26)
        startForegroundService(svc);
      else
        startService(svc);
    }
    LanService.viewing = id;
    timer.post(tick);
  }
  protected void onPause() {
    active = false;
    timer.removeCallbacks(tick);
    LanService.viewing = "";
    super.onPause();
  }
  final Runnable tick = new Runnable() {
    public void run() {
      if (!active)
        return;
      update();
      timer.postDelayed(this, 650);
    }
  };
  void update() {
    if (!ready)
      return;
    try {
      state = request("state", "id", id, "page", pg);
      if (state.optBoolean("networkWarning") &&
          SystemClock.elapsedRealtime() - lastNetworkNotice >= 60000) {
        lastNetworkNotice = SystemClock.elapsedRealtime();
        toast("局域网暂不可用，请检查 Wi-Fi 连接");
      }
      if (!id.isEmpty())
        for (int k = 0; k < rows().length(); k++) {
          JSONObject r = rows().optJSONObject(k);
          if (id.equals(r.optString("id"))) {
            title = r.optString("name");
            heading.setText(title);
            break;
          }
        }
      JSONObject done = state.optJSONObject("done");
      if (done != null) {
        if (done.has("error"))
          toast(done.optString("error"));
        else
          finishDownload(new File(done.optString("path")),
                         done.optString("token"));
      }
      String signature =
          tab + id + pg + query +
          (id.isEmpty()
               ? rows().toString() + state.optString("chats") +
                     state.optString("nick")
               : state.optString("messages") + state.optBoolean("older"));
      if (!signature.equals(last)) {
        last = signature;
        render();
      }
      lastError = "";
    } catch (Exception e) {
      String err = e.getMessage();
      if (!Objects.equals(err, lastError)) {
        lastError = err;
        toast(err);
      }
    }
  }
  JSONArray rows() {
    JSONArray r = state.optJSONArray("rows");
    return r == null ? new JSONArray() : r;
  }
  void openIntent(Intent i) {
    if (i != null && i.hasExtra("chat")) {
      String chat = i.getStringExtra("chat");
      if (chat != null && !chat.isEmpty()) {
        if (input != null)
          drafts.put(id, input.getText().toString());
        id = chat;
        title = i.getStringExtra("name");
        pg = 0;
        tab = "会话";
      }
      i.removeExtra("chat");
    }
  }
  protected void onNewIntent(Intent i) {
    super.onNewIntent(i);
    openIntent(i);
    setIntent(i);
    shell();
  }
  TextView heading;
  void shell() {
    if (active)
      LanService.viewing = id;
    input = null;
    root.removeAllViews();
    LinearLayout header = box(false);
    pad(header, 12, 0);
    add(root, header, MATCH, 64);
    if (!id.isEmpty())
      add(header, icon("back", "返回", () -> back()), 42, 44);
    TextView h =
        text(id.isEmpty() ? tab : title, id.isEmpty() ? 25 : 20, inkC(), true);
    heading = h;
    one(h);
    pad(h, 8, 0);
    stretch(header, h);
    if (!id.isEmpty()) {
      add(header, icon("more", "会话选项", () -> menu()), 42, 42);
    } else if (!tab.equals("设置")) {
      add(header, icon("refresh", "刷新在线用户", () -> {
            if (action("refresh") != null)
              toast("正在发现附近的设备");
            update();
          }), 42, 42);
      gap(header, 8);
      add(header, icon("add", "发起群聊", () -> group()), 42, 42);
    }
    if (id.isEmpty() && !tab.equals("设置")) {
      LinearLayout wrap = box(false);
      pad(wrap, 16, 4);
      add(root, wrap, MATCH, 50);
      EditText search = field("搜索会话或联系人", query);
      search.setTextSize(14);
      stretch(wrap, search);
      search.addTextChangedListener(new Watch() {
        public void afterTextChanged(Editable s) {
          query = s.toString();
          render();
        }
      });
    }
    scroll = new ScrollView(this);
    scroll.setFillViewport(true);
    body = box(true);
    pad(body, 16, 10);
    scroll.addView(body);
    stretch(root, scroll);
    LinearLayout dock = box(false);
    pad(dock, 12, 8);
    add(root, dock, MATCH, WRAP);
    bar = box(false);
    pad(bar, 8, 6);
    bar.setBackground(glass(isDark() ? 0xd8152238 : 0xe2ffffff, glassStrokeC(), 22));
    bar.setElevation(dp(4));
    add(dock, bar, MATCH, 60);
    if (id.isEmpty()) {
      String[] names = {"会话", "通讯录", "设置"},
               icons = {"chat", "users", "settings"};
      for (int i = 0; i < 3; i++) {
        final String n = names[i];
        LinearLayout cell = box(true);
        cell.setGravity(Gravity.CENTER);
        if (n.equals(tab))
          cell.setBackground(glass(0x200a7aff, 0x440a7aff, 16));
        ImageView im = new ImageView(this);
        im.setImageResource(res(icons[i]));
        im.setColorFilter(n.equals(tab) ? teal : muted);
        add(cell, im, 22, 22);
        add(cell, text(n, 11, n.equals(tab) ? teal : muted, n.equals(tab)),
            WRAP, WRAP);
        bar.addView(cell, new LinearLayout.LayoutParams(0, MATCH, 1));
        click(cell, () -> {
          tab = n;
          query = "";
          shell();
        });
      }
    } else {
      add(bar, icon("clip", "发送文件", () -> pick()), 44, 44);
      gap(bar, 6);
      input = field("输入消息...", drafts.getOrDefault(id, ""));
      stretch(bar, input);
      gap(bar, 6);
      input.setImeOptions(android.view.inputmethod.EditorInfo.IME_ACTION_SEND);
      input.setOnEditorActionListener((v, a, e) -> {
        if (a == android.view.inputmethod.EditorInfo.IME_ACTION_SEND) {
          send();
          return true;
        }
        return false;
      });
      ImageButton send = icon("send", "发送", () -> send());
      send.setColorFilter(0xffffffff);
      send.setBackground(mineBubble());
      send.setElevation(dp(3));
      add(bar, send, 44, 44);
    }
    root.setFocusableInTouchMode(true);
    root.requestFocus();
    last = "";
    update();
  }
  void render() {
    body.removeAllViews();
    if (!id.isEmpty()) {
      thread();
      return;
    }
    if (tab.equals("设置")) {
      settings();
      return;
    }
    int count = 0;
    for (int i = 0; i < rows().length(); i++) {
      JSONObject r = rows().optJSONObject(i);
      if (tab.equals("通讯录") &&
          (!r.optBoolean("online") || r.optBoolean("group")))
        continue;
      String n = r.optString("name");
      if (!n.toLowerCase().contains(query.toLowerCase()))
        continue;
      count++;
      LinearLayout row = box(false);
      row.setBackground(glass(glassFillC(), glassStrokeC(), 18));
      row.setElevation(dp(2));
      pad(row, 12, 8);
      add(body, row, MATCH, 72);
      gap(body, 8);
      int[] avCol =
          avatarPalette[Math.abs(r.optString("id").hashCode()) % avatarPalette.length];
      TextView av = text(r.optBoolean("group")
                             ? "群"
                             : n.substring(0, n.offsetByCodePoints(0, 1)),
                         18, avCol[1], true);
      av.setGravity(17);
      av.setBackground(glass(avCol[0], glassStrokeC(), 22));
      add(row, av, 44, 44);
      gap(row, 12);
      LinearLayout info = box(true);
      stretch(row, info);
      TextView name = text(n, 16, inkC(), true);
      one(name);
      add(info, name, MATCH, WRAP);
      String sub = r.optString("last");
      if (sub.isEmpty())
        sub = r.optBoolean("group")    ? "群聊"
              : r.optBoolean("online") ? "在线"
                                       : "离线";
      TextView detail = text(sub, 13, mutedC(), false);
      one(detail);
      add(info, detail, MATCH, WRAP);
      int unread = r.optInt("unread");
      if (unread > 0) {
        TextView badge = text(String.valueOf(unread), 11, 0xffffffff, true);
        badge.setGravity(17);
        pad(badge, 8, 2);
        badge.setBackground(bg(teal, 12));
        add(row, badge, WRAP, WRAP);
      } else {
        TextView end = text(r.optString("time"), 12, muted, false);
        add(row, end, WRAP, WRAP);
      }
      click(row, () -> {
        id = r.optString("id");
        title = n;
        pg = 0;
        shell();
      });
    }
    if (count == 0) {
      LinearLayout empty = box(true);
      empty.setGravity(17);
      stretch(body, empty);
      ImageView im = new ImageView(this);
      im.setImageResource(res("brand"));
      add(empty, im, 78, 78);
      gap(empty, 12);
      add(empty,
          text(query.isEmpty() ? "等待附近的设备" : "没有匹配的联系人", 14,
               muted, false),
          WRAP, WRAP);
    }
  }
  void send() {
    String t = input.getText().toString();
    if (t.trim().isEmpty())
      return;
    if (action("send", "id", id, "text", t) != null) {
      input.setText("");
      drafts.remove(id);
      pg = 0;
      update();
    }
  }
  void thread() {
    if (pg > 0 || state.optBoolean("older")) {
      LinearLayout nav = box(false);
      add(body, nav, MATCH, 42);
      if (state.optBoolean("older"))
        item(nav, "较早消息", () -> {
          pg++;
          update();
        });
      if (pg > 0)
        item(nav, "最近消息", () -> {
          pg = 0;
          update();
        });
    }
    JSONArray msgs = state.optJSONArray("messages");
    if (msgs == null)
      return;
    for (int i = 0; i < msgs.length(); i++) {
      JSONObject m = msgs.optJSONObject(i);
      boolean mine = m.optBoolean("mine");
      LinearLayout line = box(true);
      line.setGravity(mine ? Gravity.RIGHT : Gravity.LEFT);
      add(body, line, MATCH, WRAP);
      String a = m.isNull("author") || mine ? "" : m.optString("author") + "  ";
      add(line,
          text(a + m.optString("stamp") +
                   (mine ? (m.optInt("status") == 1   ? "  ✓"
                            : m.optInt("status") == 0 ? "  ◷"
                                                      : "  !")
                         : ""),
               11, muted, false),
          WRAP, WRAP);
      gap(line, 3);
      JSONObject f = m.optJSONObject("file");
      String token = f == null ? "" : f.optString("token");
      String local = getSharedPreferences("localFiles", 0).getString(token, "");
      Uri source = local.startsWith("content:") ? Uri.parse(local)
                   : local.startsWith("/") && new File(local).isFile()
                       ? AttachmentProvider.uri(token)
                       : null;
      if (f != null && (source != null || !f.optString("thumb").isEmpty()) &&
          AttachmentProvider.mime(f.optString("name")).startsWith("image/")) {
        ImageView im = new ImageView(this);
        im.setScaleType(ImageView.ScaleType.FIT_CENTER);
        im.setContentDescription("查看图片：" + f.optString("name"));
        add(line, im, 178, 124);
        if (source != null) {
          image(im, source, dp(210));
          click(im, () -> openAttachment(source, f.optString("name")));
        } else {
          try {
            byte[] data = android.util.Base64.decode(
                f.optString("thumb"), android.util.Base64.DEFAULT);
            android.graphics.BitmapFactory.Options o =
                new android.graphics.BitmapFactory.Options();
            o.inJustDecodeBounds = true;
            android.graphics.BitmapFactory.decodeByteArray(data, 0, data.length,
                                                           o);
            if (o.outWidth > 0 && o.outWidth <= 160 && o.outHeight > 0 &&
                o.outHeight <= 160)
              im.setImageBitmap(android.graphics.BitmapFactory.decodeByteArray(
                  data, 0, data.length));
          } catch (IllegalArgumentException ignored) {
          }
          click(im, () -> {
            if (!f.optBoolean("busy") &&
                action("download", "text", m.optString("text"), "sender",
                       m.optString("sender"), "dir",
                       downloads().toString()) != null) {
              previewAfter = token;
              previewRoom = id;
            }
          });
        }
      }
      TextView b =
          text(f == null
                   ? m.optString("text")
                   : "▤  " + f.optString("name") + "\n" + f.optString("size") +
                         (source != null ? " · 打开"
                          : mine         ? ""
                          : f.optBoolean("busy") ? " · " + f.optInt("pct") + "%"
                                                 : " · 下载"),
               15, mine ? 0xffffffff : inkC(), false);
      b.setMaxWidth(getResources().getDisplayMetrics().widthPixels - dp(72));
      pad(b, 15, 11);
      b.setBackground(mine ? mineBubble()
                           : glass(isDark() ? 0xe01b2b47 : 0xeeffffff,
                                   glassStrokeC(), 18));
      b.setElevation(dp(mine ? 3 : 2));
      add(line, b, WRAP, WRAP);
      if (f == null)
        b.setTextIsSelectable(true);
      if (source != null)
        click(b, () -> openAttachment(source, f.optString("name")));
      else if (f != null && !mine)
        click(b, () -> {
          if (action("download", "text", m.optString("text"), "sender",
                     m.optString("sender"), "dir",
                     downloads().toString()) != null)
            toast("正在接收文件");
        });
      if (mine && m.optInt("status") == -1)
        click(b, () -> {
          action("retry", "id", id, "mid", m.optString("id"), "text",
                 m.optString("text"));
          update();
        });
      gap(body, 12);
    }
    if (pg == 0)
      scroll.post(() -> scroll.fullScroll(View.FOCUS_DOWN));
  }
  void item(LinearLayout parent, String label, Runnable f) {
    TextView t = text(label, 15, teal, true);
    pad(t, 12, 8);
    add(parent, t, WRAP, WRAP);
    click(t, f);
  }
  void tile(String name, String value, Runnable f) {
    LinearLayout l = box(true);
    pad(l, 16, 14);
    l.setBackground(glass(glassFillC(), glassStrokeC(), 18));
    l.setElevation(dp(2));
    add(body, l, MATCH, WRAP);
    add(l, text(name, 16, inkC(), true), MATCH, WRAP);
    if (!value.isEmpty()) {
      gap(l, 4);
      add(l, text(value, 13, mutedC(), false), MATCH, WRAP);
    }
    gap(body, 10);
    click(l, f);
  }
  void settings() {
    tile("我的昵称", state.optString("nick"), () -> {
      EditText e = field("昵称", state.optString("nick"));
      new AlertDialog.Builder(this)
          .setTitle("我的昵称")
          .setView(e)
          .setNegativeButton("取消", null)
          .setPositiveButton("保存",
                             (d, w) -> {
                               action("rename", "name", e.getText().toString());
                               update();
                             })
          .show();
    });
    tile("跨网段手动探测", "无法自动扫描时，输入对方 IP 发现设备", () -> {
      EditText e = field("输入对方 IP（如 172.16.1.20）", "");
      new AlertDialog.Builder(this)
          .setTitle("跨网段手动探测")
          .setView(e)
          .setNegativeButton("取消", null)
          .setPositiveButton("探测",
                             (d, w) -> {
                               JSONObject res =
                                   action("probe", "addr", e.getText().toString());
                               if (res != null) {
                                 toast("已向 " + res.optString("addr") + " 发送探测");
                                 update();
                               }
                             })
          .show();
    });
    tile("聊天记录位置", state.optString("chats"),
         ()
             -> new AlertDialog.Builder(this)
                    .setTitle("聊天记录位置")
                    .setItems(new String[] {"应用内部存储", "应用专属外部存储"},
                              (d, w) -> {
                                File dir = w == 0
                                               ? getFilesDir()
                                               : getExternalFilesDir("chats");
                                if (dir == null) {
                                  toast("存储不可用");
                                  return;
                                }
                                action("store", "dir", dir.toString());
                                update();
                              })
                    .show());
    tile("接收文件位置",
         tree() == null ? downloads().toString()
                        : Uri.decode(tree().getLastPathSegment()),
         ()
             -> startActivityForResult(
                 new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE)
                     .addFlags(Intent.FLAG_GRANT_WRITE_URI_PERMISSION |
                               Intent.FLAG_GRANT_READ_URI_PERMISSION |
                               Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION),
                 2));
    tile(
        "备份与恢复", "",
        ()
            -> new AlertDialog.Builder(this)
                   .setItems(
                       new String[] {"导出聊天记录", "恢复聊天记录"},
                       (d, i) -> {
                         if (i == 0)
                           startActivityForResult(
                               new Intent(Intent.ACTION_CREATE_DOCUMENT)
                                   .setType("application/octet-stream")
                                   .putExtra(Intent.EXTRA_TITLE,
                                             "邻语聊天记录.linyu"),
                               3);
                         else
                           new AlertDialog.Builder(this)
                               .setTitle("恢复聊天记录？")
                               .setMessage(
                                   "合并文字和附件记录，不覆盖已有消息。备份不含附件原文件。在新设备上恢复后，请勿同时使用原设备的同一身份。")
                               .setPositiveButton(
                                   "选择备份",
                                   (x, w)
                                       -> startActivityForResult(
                                           new Intent(
                                               Intent.ACTION_OPEN_DOCUMENT)
                                               .setType("*/*"),
                                           4))
                               .setNegativeButton("取消", null)
                               .show();
                       })
                   .show());
    tile("外观主题", isDark() ? "深色曜石流体玻璃（点击切换）" : "浅色晴空流体玻璃（点击切换）", () -> {
      getPreferences(0).edit().putBoolean("dark", !isDark()).apply();
      applyRootTheme();
      shell();
    });
    tile("清空全部聊天记录", "", () -> erase(false));
  }
  void menu() {
    JSONArray m = state.optJSONArray("members");
    boolean g = m != null && m.length() > 0;
    boolean muted = getSharedPreferences("mute", 0).getBoolean(id, false);
    String[] ops = g ? new String[] {"查找聊天记录",
                                     "群成员",
                                     "邀请成员",
                                     "修改群名",
                                     muted ? "开启群提醒" : "消息免打扰",
                                     "清空此会话",
                                     "退出群聊"}
                     : new String[] {"查找聊天记录", "清空此会话"};
    new AlertDialog.Builder(this)
        .setItems(
            ops,
            (d, i) -> {
              if (i == 0) {
                searchDialog();
                return;
              }
              if (!g || i == 5) {
                erase(true);
                return;
              }
              if (i == 1) {
                ArrayList<String> names = new ArrayList<>();
                for (int k = 0; k < m.length(); k++)
                  names.add(m.optString(k));
                new AlertDialog.Builder(this)
                    .setTitle("群成员 · " + m.length())
                    .setItems(names.toArray(new String[0]), null)
                    .show();
              } else if (i == 2)
                group(true);
              else if (i == 3) {
                EditText e = field("群名", title);
                new AlertDialog.Builder(this)
                    .setTitle("修改群名")
                    .setView(e)
                    .setPositiveButton("保存",
                                       (x, w) -> {
                                         action("editRoom", "id", id, "ids",
                                                new JSONArray(), "name",
                                                e.getText().toString());
                                         update();
                                       })
                    .setNegativeButton("取消", null)
                    .show();
              } else if (i == 4) {
                getSharedPreferences("mute", 0)
                    .edit()
                    .putBoolean(id, !muted)
                    .apply();
                if (!muted)
                  getSystemService(NotificationManager.class).cancel(id, 1);
              } else
                new AlertDialog.Builder(this)
                    .setTitle("退出群聊？")
                    .setMessage("本机的群聊天记录也会删除。")
                    .setNegativeButton("取消", null)
                    .setPositiveButton("退出",
                                       (x, w) -> {
                                         if (action("editRoom", "id", id, "ids",
                                                    new JSONArray(), "leave",
                                                    true) != null) {
                                           back();
                                         }
                                       })
                    .show();
            })
        .show();
  }
  void searchDialog() {
    EditText e = field("关键词", "");
    new AlertDialog.Builder(this)
        .setTitle("查找聊天记录")
        .setView(e)
        .setPositiveButton("查找",
                           (d, w) -> {
                             String q = e.getText().toString().trim();
                             if (!q.isEmpty())
                               searchResults(q, 0);
                           })
        .setNegativeButton("取消", null)
        .show();
  }
  void searchResults(String q, int off) {
    JSONObject r = action("search", "id", id, "query", q, "offset", off);
    if (r == null)
      return;
    JSONArray a = r.optJSONArray("results");
    ArrayList<String> hits = new ArrayList<>();
    for (int k = 0; k < Math.min(50, a.length()); k++) {
      JSONArray h = a.optJSONArray(k);
      hits.add(h.optString(1) + "\n" + h.optString(0));
    }
    AlertDialog.Builder b = new AlertDialog.Builder(this).setTitle(q);
    if (hits.isEmpty())
      b.setMessage("没有匹配的消息");
    else
      b.setItems(hits.toArray(new String[0]), (d, i) -> {
        pg = a.optJSONArray(i).optInt(2);
        update();
      });
    if (a.length() > 50)
      b.setPositiveButton("下一页", (d, w) -> searchResults(q, off + 50));
    if (off > 0)
      b.setNeutralButton("上一页", (d, w) -> searchResults(q, off - 50));
    b.setNegativeButton("关闭", null).show();
  }
  void erase(boolean scoped) {
    new AlertDialog.Builder(this)
        .setTitle(scoped ? "清空此会话？" : "清空全部聊天记录？")
        .setMessage("仅删除本机记录，已接收的文件会保留。")
        .setNegativeButton("取消", null)
        .setPositiveButton("清空",
                           (d, w) -> {
                             action("clear", "id",
                                    scoped ? id : JSONObject.NULL);
                             pg = 0;
                             update();
                           })
        .show();
  }
  void group() { group(false); }
  void group(boolean invite) {
    JSONArray memberIds = state.optJSONArray("memberIds");
    HashSet<String> existing = new HashSet<>();
    if (invite && memberIds != null)
      for (int k = 0; k < memberIds.length(); k++)
        existing.add(memberIds.optString(k));
    ArrayList<String> names = new ArrayList<>(), ids = new ArrayList<>();
    for (int i = 0; i < rows().length(); i++) {
      JSONObject r = rows().optJSONObject(i);
      if (r.optBoolean("online") && !r.optBoolean("group") &&
          !existing.contains(r.optString("id"))) {
        names.add(r.optString("name"));
        ids.add(r.optString("id"));
      }
    }
    if (names.size() < (invite ? 1 : 2)) {
      toast(invite ? "没有可邀请的在线联系人" : "至少需要两位在线联系人");
      return;
    }
    boolean[] chosen = new boolean[names.size()];
    EditText e = field("群名称（选填）", "");
    AlertDialog d = new AlertDialog.Builder(this)
                        .setTitle(invite ? "邀请成员" : "发起群聊")
                        .setView(invite ? null : e)
                        .setMultiChoiceItems(names.toArray(new String[0]),
                                             chosen, (x, i, b) -> chosen[i] = b)
                        .setNegativeButton("取消", null)
                        .setPositiveButton(invite ? "邀请" : "创建", null)
                        .create();
    d.show();
    d.getButton(-1).setOnClickListener(v -> {
      JSONArray selected = new JSONArray();
      for (int i = 0; i < chosen.length; i++)
        if (chosen[i])
          selected.put(ids.get(i));
      if (invite) {
        if (selected.length() == 0) {
          toast("请选择联系人");
          return;
        }
        if (action("editRoom", "id", id, "ids", selected) != null) {
          d.dismiss();
          update();
        }
        return;
      }
      JSONObject r =
          action("group", "ids", selected, "name", e.getText().toString());
      if (r != null) {
        id = r.optString("id");
        title = e.getText().length() == 0 ? "群聊" : e.getText().toString();
        pg = 0;
        tab = "会话";
        d.dismiss();
        shell();
      }
    });
  }
  void back() {
    if (!id.isEmpty()) {
      if (input != null)
        drafts.put(id, input.getText().toString());
      id = "";
      pg = 0;
      shell();
    } else if (!tab.equals("会话")) {
      tab = "会话";
      query = "";
      shell();
    } else
      super.onBackPressed();
  }
  public void onBackPressed() { back(); }
  Uri tree() {
    String s = getPreferences(0).getString("tree", null);
    return s == null ? null : Uri.parse(s);
  }
  File downloads() {
    File d = getExternalFilesDir(Environment.DIRECTORY_DOWNLOADS);
    return d == null ? new File(getFilesDir(), "Downloads") : d;
  }
  void pick() {
    offerChat = id;
    Intent i = new Intent(Intent.ACTION_OPEN_DOCUMENT)
                   .setType("*/*")
                   .addCategory(Intent.CATEGORY_OPENABLE);
    startActivityForResult(i, 1);
  }
  protected void onActivityResult(int req, int result, Intent data) {
    super.onActivityResult(req, result, data);
    if (result != RESULT_OK || data == null || data.getData() == null)
      return;
    Uri u = data.getData();
    if (req == 2) {
      try {
        getContentResolver().takePersistableUriPermission(
            u, data.getFlags() & (Intent.FLAG_GRANT_READ_URI_PERMISSION |
                                  Intent.FLAG_GRANT_WRITE_URI_PERMISSION));
        getPreferences(0).edit().putString("tree", u.toString()).apply();
        last = "";
        update();
      } catch (Exception e) {
        toast("无法访问该目录");
      }
      return;
    }
    if (req == 3 || req == 4) {
      new Thread(() -> {
        File tmp = null;
        try {
          tmp = File.createTempFile("history-", ".tmp", getCacheDir());
          if (req == 3) {
            request("export", "path", tmp.getPath());
            try (InputStream in = new FileInputStream(tmp);
                 OutputStream out =
                     getContentResolver().openOutputStream(u, "wt")) {
              copy(in, out);
            }
            runOnUiThread(() -> toast("聊天记录已导出"));
          } else {
            try (InputStream in = getContentResolver().openInputStream(u);
                 OutputStream out = new FileOutputStream(tmp)) {
              copy(in, out);
            }
            int n = request("import", "path", tmp.getPath()).getInt("count");
            runOnUiThread(() -> {
              update();
              toast("已恢复 " + n + " 条消息");
            });
          }
        } catch (Exception e) {
          runOnUiThread(() -> toast("操作失败：" + e.getMessage()));
        } finally {
          if (tmp != null)
            tmp.delete();
        }
      }).start();
      return;
    }
    if (req != 1)
      return;
    String dest = offerChat;
    new Thread(() -> {
      try {
        String n = "附件";
        try (Cursor c = getContentResolver().query(
                 u, new String[] {OpenableColumns.DISPLAY_NAME}, null, null,
                 null)) {
          if (c != null && c.moveToFirst())
            n = c.getString(0);
        }
        if (n == null || n.isEmpty() || n.equals(".") || n.equals("..") ||
            n.contains("/") || n.contains("\\"))
          throw new IOException("文件名无效");
        File dir = new File(getCacheDir(), "shares/" + UUID.randomUUID());
        if (!dir.mkdirs())
          throw new IOException("缓存不可用");
        File file = new File(dir, n);
        try (InputStream in = getContentResolver().openInputStream(u);
             OutputStream out = new FileOutputStream(file)) {
          copy(in, out);
        } catch (Exception ex) {
          file.delete();
          throw ex;
        }
        String token = request("offer", "id", dest, "path", file.toString(),
                               "thumb", thumbnail(file))
                           .getString("token");
        remember(token, file.getPath());
        runOnUiThread(() -> {
          update();
          toast("附件已发送");
        });
      } catch (Exception e) {
        runOnUiThread(() -> toast(e.getMessage()));
      }
    }).start();
  }
  void remember(String token, String uri) {
    getSharedPreferences("localFiles", 0).edit().putString(token, uri).apply();
  }
  static final java.util.concurrent.ExecutorService images =
      java.util.concurrent.Executors.newSingleThreadExecutor();
  final android.util.LruCache<String, android.graphics.Bitmap> thumbs =
      new android.util.LruCache<String, android.graphics.Bitmap>(8 * 1024 *
                                                                 1024) {
        protected int sizeOf(String k, android.graphics.Bitmap b) {
          return b.getByteCount();
        }
      };
  void image(ImageView im, Uri uri, int size) {
    String key = uri + ":" + size;
    android.graphics.Bitmap cached = thumbs.get(key);
    if (cached != null) {
      im.setImageBitmap(cached);
      return;
    }
    images.execute(() -> {
      try {
        android.graphics.BitmapFactory.Options o =
            new android.graphics.BitmapFactory.Options();
        o.inJustDecodeBounds = true;
        try (InputStream in = getContentResolver().openInputStream(uri)) {
          android.graphics.BitmapFactory.decodeStream(in, null, o);
        }
        o.inSampleSize = 1;
        while (Math.max(o.outWidth, o.outHeight) / (long)o.inSampleSize >
               size * 2L)
          o.inSampleSize *= 2;
        o.inJustDecodeBounds = false;
        try (InputStream in = getContentResolver().openInputStream(uri)) {
          android.graphics.Bitmap bitmap =
              android.graphics.BitmapFactory.decodeStream(in, null, o);
          if (bitmap != null) {
            if (size < 1000)
              thumbs.put(key, bitmap);
            runOnUiThread(() -> im.setImageBitmap(bitmap));
          }
        }
      } catch (Exception ignored) {
      }
    });
  }
  void openAttachment(Uri u, String name) {
    String mime = AttachmentProvider.mime(name);
    if (mime.startsWith("image/")) {
      ImageView v = new ImageView(this);
      v.setScaleType(ImageView.ScaleType.FIT_CENTER);
      Dialog d = new Dialog(
          this, android.R.style.Theme_Material_NoActionBar_Fullscreen);
      d.setContentView(v);
      v.setBackgroundColor(0xff101414);
      v.setContentDescription("关闭图片");
      v.setOnClickListener(x -> d.dismiss());
      d.show();
      image(v, u,
            Math.min(2048, getResources().getDisplayMetrics().widthPixels));
      return;
    }
    try {
      startActivity(new Intent(Intent.ACTION_VIEW)
                        .setDataAndType(u, mime)
                        .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION));
    } catch (Exception e) {
      toast("没有可打开此文件的应用，或文件已被移动");
    }
  }
  String previewAfter = "", previewRoom = "";
  void previewReady(String token, Uri u, String name) {
    if (token.equals(previewAfter)) {
      previewAfter = "";
      if (active && id.equals(previewRoom))
        openAttachment(u, name);
    }
  }
  static String thumbnail(File f) {
    if (!AttachmentProvider.mime(f.getName()).startsWith("image/"))
      return "";
    android.graphics.BitmapFactory.Options o =
        new android.graphics.BitmapFactory.Options();
    o.inJustDecodeBounds = true;
    android.graphics.BitmapFactory.decodeFile(f.toString(), o);
    if (o.outWidth < 1 || o.outHeight < 1)
      return "";
    int side = Math.max(o.outWidth, o.outHeight);
    o.inSampleSize = 1;
    while (side / (long)o.inSampleSize > 160)
      o.inSampleSize *= 2;
    o.inJustDecodeBounds = false;
    android.graphics.Bitmap b =
        android.graphics.BitmapFactory.decodeFile(f.toString(), o);
    if (b == null)
      return "";
    try {
      for (int width : new int[] {128, 80, 48}) {
        float ratio =
            Math.min(1f, width / (float)Math.max(b.getWidth(), b.getHeight()));
        android.graphics.Bitmap small =
            android.graphics.Bitmap.createScaledBitmap(
                b, Math.max(1, Math.round(b.getWidth() * ratio)),
                Math.max(1, Math.round(b.getHeight() * ratio)), true);
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        small.compress(android.graphics.Bitmap.CompressFormat.JPEG, 50, out);
        if (small != b)
          small.recycle();
        if (out.size() <= 1900)
          return android.util.Base64.encodeToString(
              out.toByteArray(), android.util.Base64.NO_WRAP);
      }
      return "";
    } finally {
      b.recycle();
    }
  }
  void finishDownload(File p, String token) {
    remember(token, p.toString());
    last = "";
    Uri t = tree();
    if (t == null) {
      previewReady(token, AttachmentProvider.uri(token), p.getName());
      toast("已保存：" + p);
      return;
    }
    new Thread(() -> {
      Uri target = null;
      try {
        Uri parent = DocumentsContract.buildDocumentUriUsingTree(
            t, DocumentsContract.getTreeDocumentId(t));
        target = DocumentsContract.createDocument(
            getContentResolver(), parent, AttachmentProvider.mime(p.getName()),
            p.getName());
        if (target == null)
          throw new IOException();
        try (InputStream in = new FileInputStream(p);
             OutputStream out = getContentResolver().openOutputStream(target)) {
          copy(in, out);
        }
        final Uri saved = target;
        remember(token, target.toString());
        p.delete();
        runOnUiThread(() -> {
          last = "";
          update();
          previewReady(token, saved, p.getName());
          toast("已保存：" + p.getName());
        });
      } catch (Exception e) {
        if (target != null)
          try {
            DocumentsContract.deleteDocument(getContentResolver(), target);
          } catch (Exception ignored) {
          }
        runOnUiThread(() -> toast("目标目录不可写，文件已保留：" + p));
      }
    }).start();
  }
  static void copy(InputStream in, OutputStream out) throws IOException {
    byte[] b = new byte[65536];
    long total = 0;
    int n;
    while ((n = in.read(b)) != -1) {
      total += n;
      if (total > 1073741824L)
        throw new IOException("文件不能超过 1 GiB");
      out.write(b, 0, n);
    }
  }
  abstract static class Watch implements TextWatcher {
    public void beforeTextChanged(CharSequence s, int a, int c, int f) {}
    public void onTextChanged(CharSequence s, int a, int b, int c) {}
  }
}
