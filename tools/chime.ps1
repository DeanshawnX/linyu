# Regenerate the two-note notification sound (FFmpeg with libmp3lame).
$ErrorActionPreference = 'Stop'
$source = 'aevalsrc=0.16*sin(2*PI*660*t)*exp(-8*t)+0.13*sin(2*PI*880*(t-0.13))*exp(-8*max(0\,t-0.13))*gte(t\,0.13):s=44100:d=0.85'
& ffmpeg -v error -y -f lavfi -i $source -af 'afade=t=in:d=0.008,afade=t=out:st=0.70:d=0.15' -codec:a libmp3lame -b:a 96k "$PSScriptRoot/../assets/chime.mp3"
if ($LASTEXITCODE) { throw 'FFmpeg could not generate the notification sound.' }
