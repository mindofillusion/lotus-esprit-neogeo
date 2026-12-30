from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
import base64,pathlib,subprocess,re,os
root=pathlib.Path(__file__).resolve().parent
os.chdir(root)
class Render(BaseHTTPRequestHandler):
 def log_message(self,*a):pass
 def do_GET(self):
  if self.path=='/plan':
   self.send_response(200);self.end_headers();self.wfile.write(pathlib.Path("plan.json").read_bytes());return
  self.send_response(200);self.send_header('Content-Type','text/html');self.end_headers();self.wfile.write(open('capture.html','rb').read())
 def do_POST(self):
  if self.headers.get('Origin')!=url:return self.send_error(403)
  data=self.rfile.read(int(self.headers['content-length']))
  if self.path=='/log':print(data[:600],flush=True)
  elif re.fullmatch('/[a-z0-9]+',self.path) and data.startswith(b'data:image/png;base64,'):
   pathlib.Path('sketchfab/'+self.path[1:]+'.png').write_bytes(base64.b64decode(data.split(b',')[1]))
  self.send_response(200);self.end_headers()
server=ThreadingHTTPServer(('127.0.0.1',0),Render)
url='http://127.0.0.1:'+str(server.server_port)
print(url,flush=True)

server.serve_forever()
