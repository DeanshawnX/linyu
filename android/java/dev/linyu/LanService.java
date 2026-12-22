package dev.linyu;
import android.app.*;
import android.content.*;
import android.net.wifi.WifiManager;
import android.os.*;
import java.util.*;
import org.json.*;
public class LanService extends Service {
  static final String ONLINE = "lan.online", MSG = "lan.messages";
  static final int SERVICE = 41;
  static volatile String viewing = "";
  HandlerThread worker;
  Handler loop;
  NotificationManager nm;
  WifiManager.MulticastLock wifi;
  HashMap<String, String> seen = new HashMap<>();
  public IBinder onBind(Intent i) { return null; }
  Notification.Builder builder(String channel) {
    return Build.VERSION.SDK_INT >= 26 ? new Notification.Builder(this, channel)
                                       : new Notification.Builder(this);
  }
  PendingIntent open(String id, String name) {
    Intent i = new Intent(this, Main.class)
                   .setAction("dev.linyu.OPEN")
                   .setData(new android.net.Uri.Builder()
                                .scheme("linyu")
                                .authority("chat")
                                .appendPath(id)
                                .build())
                   .putExtra("chat", id)
                   .putExtra("name", name)
                   .addFlags(Intent.FLAG_ACTIVITY_CLEAR_TOP |
                             Intent.FLAG_ACTIVITY_SINGLE_TOP);
    return PendingIntent.getActivity(this, 0, i,
                                     PendingIntent.FLAG_UPDATE_CURRENT |
                                         PendingIntent.FLAG_IMMUTABLE);
  }
  public void onCreate() {
    super.onCreate();
    nm = getSystemService(NotificationManager.class);
    if (Build.VERSION.SDK_INT >= 26) {
      nm.createNotificationChannel(new NotificationChannel(
          ONLINE, "局域网连接", NotificationManager.IMPORTANCE_LOW));
      nm.createNotificationChannel(new NotificationChannel(
          MSG, "聊天消息", NotificationManager.IMPORTANCE_DEFAULT));
    }
    startForeground(SERVICE, builder(ONLINE)
                                 .setSmallIcon(R.drawable.chat)
                                 .setGroup("connection")
                                 .setOngoing(true)
                                 .setContentTitle("邻语 · 局域网在线")
                                 .setContentIntent(open("", ""))
                                 .build());
    WifiManager wm =
        (WifiManager)getApplicationContext().getSystemService(WIFI_SERVICE);
    if (wm != null) {
      wifi = wm.createMulticastLock("linyu-lan");
      wifi.acquire();
    }
    worker = new HandlerThread("linyu-lan");
    worker.start();
    loop = new Handler(worker.getLooper());
    loop.post(run);
  }
  Runnable run = new Runnable() {
    public void run() {
      try {
        JSONObject init =
            new JSONObject(Main.call(new JSONObject()
                                         .put("cmd", "init")
                                         .put("path", getFilesDir().getPath())
                                         .put("name", Build.MODEL)
                                         .toString()));
        if (init.has("error"))
          throw new IllegalStateException(init.optString("error"));
        JSONArray all = new JSONObject(Main.call("{\"cmd\":\"poll\"}"))
                            .getJSONArray("notes");
        HashMap<String, String> now = new HashMap<>();
        for (int j = 0; j < all.length(); j++) {
          JSONObject r = all.getJSONObject(j);
          String id = r.getString("id"), name = r.getString("name");
          int n = r.getInt("count");
          String mid = r.getString("mid");
          now.put(id, mid);
          if (id.equals(viewing) ||
              getSharedPreferences("mute", 0).getBoolean(id, false)) {
            nm.cancel(id, 1);
            continue;
          }
          if (!mid.equals(seen.get(id))) {
            Notification.Builder b =
                builder(MSG)
                    .setSmallIcon(R.drawable.chat)
                    .setContentTitle(name)
                    .setContentText(r.optString("text"))
                    .setGroup("conversation." + id)
                    .setNumber(n)
                    .setAutoCancel(true)
                    .setVisibility(Notification.VISIBILITY_PRIVATE)
                    .setContentIntent(open(id, name));
            nm.notify(id, 1, b.build());
          }
        }
        for (String id : seen.keySet())
          if (!now.containsKey(id))
            nm.cancel(id, 1);
        seen = now;
      } catch (Exception e) {
        android.util.Log.w("LinyuLAN", "后台收信", e);
      }
      loop.postDelayed(this, 850);
    }
  };
  public int onStartCommand(Intent i, int flags, int start) {
    return START_STICKY;
  }
  public void onDestroy() {
    loop.removeCallbacksAndMessages(null);
    worker.quitSafely();
    if (wifi != null && wifi.isHeld())
      wifi.release();
    super.onDestroy();
  }
}
