#requires -Version 5.1
[CmdletBinding()]
param(
    [Parameter(Mandatory=$true,Position=0)][ValidateRange(1,100)][int]$Count,
    [switch]$Reply,
    [ValidateRange(1,65535)][int]$Port=42781
)
$ErrorActionPreference='Stop'
$loop=[Net.IPAddress]::Loopback
$dest=[Net.IPEndPoint]::new($loop,$Port)
$users=[Collections.Generic.List[object]]::new()
function Send-Packet($u,$body){
    $wire=@{proto='linyu/1';from=$u.Id;name=$u.Name;body=$body} | ConvertTo-Json -Depth 10 -Compress
    $bytes=[Text.Encoding]::UTF8.GetBytes($wire)
    [void]$u.Socket.Send($bytes,$bytes.Length,$dest)
}
try {
    for($i=1;$i -le $Count;$i++){
        $sock=[Net.Sockets.UdpClient]::new([Net.IPEndPoint]::new($loop,0))
        # Ignore Windows' UDP port-unreachable notice if the app starts after the script.
        if($env:OS -eq 'Windows_NT'){[void]$sock.Client.IOControl(-1744830452,[BitConverter]::GetBytes($false),$null)}
        $users.Add([pscustomobject]@{Id=('a781d26a-e519-491f-b179-{0:D12}' -f $i);Name=('模拟用户{0:D3}' -f $i);Socket=$sock;Seen=[Collections.Generic.HashSet[string]]::new();Order=[Collections.Generic.Queue[string]]::new()})
    }
    Write-Host "正在本机模拟 $Count 位邻语用户。打开通讯录查看；Ctrl+C 停止。"
    $clock=[Diagnostics.Stopwatch]::StartNew();$next=0
    while($true){
        if($clock.ElapsedMilliseconds -ge $next){foreach($u in $users){Send-Packet $u 'Hello'};$next=$clock.ElapsedMilliseconds+5000}
        foreach($u in $users){
            for($j=0;$j -lt 12 -and $u.Socket.Available -gt 0;$j++){
                $remote=[Net.IPEndPoint]::new($loop,0);$bytes=$u.Socket.Receive([ref]$remote)
                if(!$remote.Equals($dest)){continue}
                try{$w=[Text.Encoding]::UTF8.GetString($bytes)|ConvertFrom-Json -ErrorAction Stop}catch{continue}
                if($w.proto -ne 'linyu/1'){continue};$body=$w.body
                if($body -is [string]){if($body -eq 'Hello'){Send-Packet $u 'Here'};continue}
                if($body.Text -and $body.Text.to -eq $u.Id){
                    $msg=$body.Text;Send-Packet $u @{Ack=@{to=$w.from;id=$msg.id}}
                    $key="$($w.from)/$($msg.id)"
                    if($Reply -and $u.Seen.Add($key)){
                        $u.Order.Enqueue($key);if($u.Order.Count -gt 2048){[void]$u.Seen.Remove($u.Order.Dequeue())}
                        Send-Packet $u @{Text=@{to=$w.from;id=([guid]::NewGuid().ToString());text="收到，我是$($u.Name)。"}}
                    }
                }elseif($body.Group -and $body.Group.to -eq $u.Id){
                    $g=$body.Group;Send-Packet $u @{GroupAck=@{to=$w.from;room=$g.room.id;id=$g.id}}
                }
            }
        }
        Start-Sleep -Milliseconds 100
    }
} finally {foreach($u in $users){$u.Socket.Dispose()}}
