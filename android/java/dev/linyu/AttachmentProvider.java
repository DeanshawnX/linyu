package dev.linyu;
import android.content.*;
import android.database.*;
import android.net.Uri;
import android.os.*;
import android.provider.OpenableColumns;
import android.webkit.MimeTypeMap;
import java.io.*;
public class AttachmentProvider extends ContentProvider {
  static final String AUTH = "dev.linyu.attachments";
  static String mime(String n) {
    int i = n.lastIndexOf('.');
    String t = i < 0
                   ? null
                   : MimeTypeMap.getSingleton().getMimeTypeFromExtension(
                         n.substring(i + 1).toLowerCase(java.util.Locale.ROOT));
    return t == null ? "application/octet-stream" : t;
  }
  static Uri uri(String key) {
    return new Uri.Builder()
        .scheme("content")
        .authority(AUTH)
        .appendPath(key)
        .build();
  }
  File file(Uri uri) {
    String k = uri.getLastPathSegment();
    String s =
        getContext().getSharedPreferences("localFiles", 0).getString(k, "");
    if (!s.startsWith("/"))
      throw new IllegalArgumentException("文件不存在");
    return new File(s);
  }
  public boolean onCreate() { return true; }
  public String getType(Uri u) { return mime(file(u).getName()); }
  public ParcelFileDescriptor openFile(Uri u, String m)
      throws FileNotFoundException {
    if (!"r".equals(m))
      throw new FileNotFoundException();
    return ParcelFileDescriptor.open(file(u),
                                     ParcelFileDescriptor.MODE_READ_ONLY);
  }
  public Cursor query(Uri u, String[] p, String s, String[] a, String order) {
    File f = file(u);
    if (p == null)
      p = new String[] {OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE};
    MatrixCursor c = new MatrixCursor(p);
    MatrixCursor.RowBuilder r = c.newRow();
    for (String col : p)
      r.add(col.equals(OpenableColumns.DISPLAY_NAME) ? f.getName()
            : col.equals(OpenableColumns.SIZE)       ? f.length()
                                                     : null);
    return c;
  }
  public Uri insert(Uri u, ContentValues v) {
    throw new UnsupportedOperationException();
  }
  public int delete(Uri u, String s, String[] a) {
    throw new UnsupportedOperationException();
  }
  public int update(Uri u, ContentValues v, String s, String[] a) {
    throw new UnsupportedOperationException();
  }
}
