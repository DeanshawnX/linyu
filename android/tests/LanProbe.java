import org.json.*;
import java.net.*;
import java.nio.charset.StandardCharsets;
import java.util.*;
// Runs as an independent UDP peer inside the emulator; never opens the user's
// database.
public class LanProbe {
  public static void main(String[] args) throws Exception {
    String my = UUID.randomUUID().toString(),
           mid = UUID.randomUUID().toString(), phone = null;
    DatagramSocket s = new DatagramSocket();
    s.setSoTimeout(700);
    InetSocketAddress dest = new InetSocketAddress("127.0.0.1", 42781);
    boolean ack = false;
    for (int i = 0; i < 120; i++) {
      JSONObject pkt = new JSONObject()
                           .put("proto", "linyu/1")
                           .put("from", my)
                           .put("name", "桌面测试端");
      Object body =
          phone == null ? "Hello"
          : !ack        ? new JSONObject().put(
                       "Text", new JSONObject()
                                   .put("id", mid)
                                   .put("to", phone)
                                   .put("text", "手机端已连接，收到请回复。"))
                 : "Here";
      send(s, pkt, body, dest);
      byte[] b = new byte[32000];
      DatagramPacket p = new DatagramPacket(b, b.length);
      try {
        s.receive(p);
      } catch (SocketTimeoutException e) {
        continue;
      }
      JSONObject w = new JSONObject(
          new String(b, 0, p.getLength(), StandardCharsets.UTF_8));
      phone = w.getString("from");
      JSONObject obj = w.optJSONObject("body");
      if (obj != null && obj.has("Ack")) {
        if (!ack)
          System.out.println("ANDROID_RECEIPT " + obj);
        ack = true;
      }
      if (obj != null && obj.has("Text")) {
        JSONObject m = obj.getJSONObject("Text");
        System.out.println("ANDROID_REPLY " + m);
        send(
            s, pkt,
            new JSONObject().put(
                "Ack",
                new JSONObject().put("to", phone).put("id", m.getString("id"))),
            dest);
        return;
      }
      Thread.sleep(600);
    }
    throw new RuntimeException("no reply");
  }
  static void send(DatagramSocket s, JSONObject p, Object b, SocketAddress a)
      throws Exception {
    byte[] bytes = p.put("body", b).toString().getBytes(StandardCharsets.UTF_8);
    s.send(new DatagramPacket(bytes, bytes.length, a));
  }
}
