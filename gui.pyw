import logging
import re
import subprocess
import sys
from pathlib import Path

import wx


class GeneratorGUI(wx.Frame):
    def __init__(self):
        super().__init__(None, title="Generador de etiquetas", size=(560, 430))
        logging.basicConfig(
            filename="gui.log",
            level=logging.INFO,
            format="%(asctime)s - %(levelname)s - %(message)s",
            encoding="utf-8",
        )
        logging.info("Iniciando aplicación.")
        self.process = None
        self.generator = self.find_generator()
        self.create_ui()
        self.Bind(wx.EVT_CLOSE, self.on_close)
        self.Centre()
        self.load_templates()

    def find_generator(self):
        base_dir = (
            Path(sys.executable).resolve().parent
            if getattr(sys, "frozen", False)
            else Path(__file__).resolve().parent
        )
        generator = base_dir / "generador-etiquetas.exe"
        return generator if generator.exists() else Path("generador-etiquetas.exe")

    def create_ui(self):
        panel = wx.Panel(self)
        main = wx.BoxSizer(wx.VERTICAL)

        box = wx.StaticBoxSizer(wx.StaticBox(panel, label="Plantilla"), wx.VERTICAL)
        self.template_choice = wx.Choice(panel)
        self.template_choice.SetName("Plantilla")
        box.Add(self.template_choice, 0, wx.EXPAND | wx.ALL, 8)
        main.Add(box, 0, wx.EXPAND | wx.LEFT | wx.RIGHT | wx.TOP, 10)

        box = wx.StaticBoxSizer(wx.StaticBox(panel, label="Tipo de código"), wx.HORIZONTAL)
        self.rb_qr = wx.RadioButton(panel, label="Códigos QR", style=wx.RB_GROUP)
        self.rb_aztec = wx.RadioButton(panel, label="Códigos Aztec")
        self.rb_code128 = wx.RadioButton(panel, label="Códigos de barras")
        self.rb_qr.SetName("Códigos QR")
        self.rb_aztec.SetName("Códigos Aztec")
        self.rb_code128.SetName("Códigos de barras")
        for ctrl in (self.rb_qr, self.rb_aztec, self.rb_code128):
            ctrl.Bind(wx.EVT_RADIOBUTTON, self.on_code_type_changed)
            box.Add(ctrl, 0, wx.ALL, 8)
        main.Add(box, 0, wx.EXPAND | wx.LEFT | wx.RIGHT | wx.TOP, 10)

        box = wx.StaticBoxSizer(wx.StaticBox(panel, label="Cantidad"), wx.VERTICAL)
        self.quantity = wx.TextCtrl(panel, value="1p")
        self.quantity.SetName("Cantidad de etiquetas")
        self.quantity.SetToolTip("Número de etiquetas. También admite, por ejemplo, 2P.")
        box.Add(self.quantity, 0, wx.EXPAND | wx.ALL, 8)
        main.Add(box, 0, wx.EXPAND | wx.LEFT | wx.RIGHT | wx.TOP, 10)

        box = wx.StaticBoxSizer(wx.StaticBox(panel, label="Máscara de identificadores"), wx.VERTICAL)
        self.mask = wx.TextCtrl(panel, value="%h32")
        self.mask.SetName("Máscara de identificadores")
        box.Add(self.mask, 0, wx.EXPAND | wx.ALL, 8)
        main.Add(box, 0, wx.EXPAND | wx.LEFT | wx.RIGHT | wx.TOP, 10)

        box = wx.StaticBoxSizer(wx.StaticBox(panel, label="Al terminar"), wx.HORIZONTAL)
        self.open_check = wx.CheckBox(panel, label="Abrir")
        self.print_check = wx.CheckBox(panel, label="Imprimir")
        self.close_check = wx.CheckBox(panel, label="Cerrar tras generación")
        self.open_check.SetName("Abrir PDF")
        self.print_check.SetName("Imprimir PDF")
        self.close_check.SetName("Cerrar al terminar")
        self.open_check.Bind(wx.EVT_CHECKBOX, self.on_action_changed)
        self.print_check.Bind(wx.EVT_CHECKBOX, self.on_action_changed)
        self.close_check.Disable()
        box.Add(self.open_check, 0, wx.ALL, 8)
        box.Add(self.print_check, 0, wx.ALL, 8)
        box.Add(self.close_check, 0, wx.ALL, 8)
        main.Add(box, 0, wx.LEFT | wx.RIGHT | wx.TOP, 10)

        buttons = wx.BoxSizer(wx.HORIZONTAL)
        self.generate_button = wx.Button(panel, label="Generar")
        self.generate_button.SetDefault()
        self.cancel_button = wx.Button(panel, label="Cancelar")
        self.cancel_button.Disable()
        self.generate_button.Bind(wx.EVT_BUTTON, self.on_generate)
        self.cancel_button.Bind(wx.EVT_BUTTON, self.on_cancel)
        buttons.Add(self.generate_button, 0, wx.RIGHT, 10)
        buttons.Add(self.cancel_button, 0)
        main.Add(buttons, 0, wx.ALIGN_RIGHT | wx.ALL, 10)

        self.status = wx.StaticText(panel, label="Cargando plantillas...")
        self.status.SetName("Estado")
        main.Add(self.status, 0, wx.EXPAND | wx.LEFT | wx.RIGHT | wx.BOTTOM, 10)
        panel.SetSizer(main)

    def set_status(self, text):
        self.status.SetLabel(text)

    def show_error(self, message):
        wx.MessageBox(message, "Generador de etiquetas", wx.OK | wx.ICON_ERROR, self)

    def load_templates(self):
        logging.info("Consultando plantillas.")
        if not self.generator.exists():
            msg = f"No se encuentra el ejecutable: {self.generator}"
            logging.error(msg)
            self.generate_button.Disable()
            self.set_status(msg)
            self.show_error(f"No se encuentra generador-etiquetas.exe en:\n\n{self.generator}")
            return
        try:
            result = subprocess.run(
                [str(self.generator), "templates", "--list"],
                capture_output=True,
                text=True,
                encoding="utf-8",
                errors="replace",
                creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
                timeout=15,
            )
        except (OSError, subprocess.SubprocessError) as exc:
            logging.exception("Error al ejecutar generador-etiquetas.exe para listar plantillas.")
            self.generate_button.Disable()
            self.set_status("Error al consultar las plantillas")
            self.show_error(f"No se pudieron obtener las plantillas.\n\n{exc}")
            return
        if result.returncode != 0:
            error = result.stderr.strip() or result.stdout.strip()
            logging.error(f"Error al listar plantillas. Código: {result.returncode}. Salida: {error}")
            self.generate_button.Disable()
            self.set_status("Error al consultar las plantillas")
            self.show_error("El generador no pudo listar las plantillas.\n\n" + (error or f"Código de salida: {result.returncode}"))
            return
        logging.info("Plantillas cargadas correctamente.")
        templates = self.parse_templates(result.stdout)
        self.template_choice.Clear()
        if not templates:
            logging.warning("No se encontraron plantillas interpretables.")
            self.generate_button.Disable()
            self.set_status("No se encontraron plantillas")
            self.show_error("No se pudieron interpretar las plantillas devueltas por el generador.")
            return
        for template_id, template_name in templates:
            display = f"{template_id} - {template_name}" if template_id else template_name
            self.template_choice.Append(display, clientData=template_id or template_name)
        self.template_choice.SetSelection(0)
        self.set_status(f"{len(templates)} plantilla(s) disponible(s)")

    @staticmethod
    def parse_templates(output):
        ansi_re = re.compile(r"\x1B(?:[@-Z\\-_]|\[[0-?]*[ -/]*[@-~])")
        templates = []
        ignored = {"plantillas", "templates", "nombre", "name", "número", "numero", "number"}
        for raw_line in output.splitlines():
            line = ansi_re.sub("", raw_line).strip()
            if not line or line.lower() in ignored or re.match(r"^=+$", line):
                continue
            match = re.match(r"^(\d+)\s*(?:[-:.)]\s*|\s+)(.+?)\s*$", line)
            if match:
                templates.append((match.group(1), match.group(2).strip()))
            else:
                templates.append(("", line))
        result = []
        seen = set()
        for item in templates:
            if item not in seen:
                seen.add(item)
                result.append(item)
        return result

    def on_action_changed(self, event):
        checkbox = event.GetEventObject()
        if checkbox == self.open_check and self.open_check.GetValue():
            self.print_check.SetValue(False)
        elif checkbox == self.print_check and self.print_check.GetValue():
            self.open_check.SetValue(False)
            
        open_val = self.open_check.GetValue()
        print_val = self.print_check.GetValue()
        
        if not open_val and not print_val:
            self.close_check.Disable()
            self.close_check.SetValue(False)
        else:
            self.close_check.Enable(True)
            if open_val:
                self.close_check.SetValue(True)
            elif print_val:
                self.close_check.SetValue(False)
            
        event.Skip()

    def on_code_type_changed(self, event):
        if self.rb_qr.GetValue() or self.rb_aztec.GetValue():
            self.mask.SetValue("%h32")
        elif self.rb_code128.GetValue():
            self.mask.SetValue("%A{12}")
        event.Skip()

    def get_selected_template(self):
        selection = self.template_choice.GetSelection()
        return None if selection == wx.NOT_FOUND else self.template_choice.GetClientData(selection)

    def on_generate(self, event):
        if self.process is not None:
            return
        template = self.get_selected_template()
        quantity = self.quantity.GetValue().strip()
        mask = self.mask.GetValue().strip()
        if not template:
            self.show_error("Selecciona una plantilla.")
            return
        if not quantity:
            self.show_error("Introduce la cantidad de etiquetas.")
            self.quantity.SetFocus()
            return
        if not mask:
            self.show_error("Introduce una máscara de identificadores.")
            self.mask.SetFocus()
            return
        code_type = "qr" if self.rb_qr.GetValue() else "code128" if self.rb_code128.GetValue() else "aztec"
        args = [str(self.generator), code_type, quantity, "--template", str(template), "--id-format", mask]
        if self.open_check.GetValue():
            args.append("--open")
        elif self.print_check.GetValue():
            args.append("--print")
        
        logging.info(f"Iniciando generación: {' '.join(args)}")
        
        self.set_running(True)
        self.set_status("Generando etiquetas...")
        try:
            self.process = subprocess.Popen(
                args,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                text=True,
                encoding="utf-8",
                errors="replace",
                creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
            )
        except OSError as exc:
            logging.exception("No se pudo iniciar generador-etiquetas.exe.")
            self.process = None
            self.set_running(False)
            self.show_error(f"No se pudo iniciar generador-etiquetas.exe.\n\n{exc}")
            return
        self.poll_process()

    def poll_process(self):
        if self.process is None:
            return
        result = self.process.poll()
        if result is None:
            wx.CallLater(100, self.poll_process)
            return
        stdout, stderr = self.process.communicate()
        self.process = None
        self.set_running(False)
        if result == 0:
            logging.info("Generación completada correctamente.")
            self.set_status("Generación completada correctamente")
            if self.close_check.GetValue() and self.close_check.IsEnabled():
                self.Close()
            else:
                wx.MessageBox("Las etiquetas se han generado correctamente.", "Generador de etiquetas", wx.OK | wx.ICON_INFORMATION, self)
        else:
            error = stderr.strip() or stdout.strip()
            logging.error(f"Generación fallida. Código: {result}. Salida: {error}")
            self.set_status(f"Error del generador (código {result})")
            self.show_error("La generación ha fallado.\n\n" + (error or f"Código de salida: {result}"))

    def set_running(self, running):
        for ctrl in (self.generate_button, self.template_choice, self.rb_qr, self.rb_aztec, self.rb_code128, self.quantity, self.mask):
            ctrl.Enable(not running)
        self.cancel_button.Enable(running)
        if running:
            self.open_check.Disable()
            self.print_check.Disable()
            self.close_check.Disable()
        else:
            self.open_check.Enable()
            self.print_check.Enable()
            self.close_check.Enable()

    def on_cancel(self, event):
        if self.process is None:
            return
        answer = wx.MessageBox("¿Quieres cancelar la generación en curso?", "Cancelar", wx.YES_NO | wx.ICON_QUESTION, self)
        if answer == wx.YES:
            logging.info("Cancelando generación por usuario.")
            try:
                self.process.terminate()
            except OSError:
                pass
            self.set_status("Cancelando...")
            self.cancel_button.Disable()

    def on_close(self, event):
        if self.process is not None:
            answer = wx.MessageBox("Hay una generación en curso. ¿Quieres cerrarla?", "Cerrar", wx.YES_NO | wx.ICON_QUESTION, self)
            if answer != wx.YES:
                event.Veto()
                return
            try:
                self.process.terminate()
            except OSError:
                pass
        self.Destroy()


class App(wx.App):
    def OnInit(self):
        frame = GeneratorGUI()
        frame.Show()
        return True


if __name__ == "__main__":
    App(False).MainLoop()
