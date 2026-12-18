#include <QtWidgets>
#include <QtNetwork>
#include <QSystemTrayIcon>

static QStringList targets(const QString &report) {
    QStringList found;
    QRegularExpression header(R"(^\s*\d+:\s*(.+)$)");
    for (auto line : report.split('\n')) {
        auto m = header.match(line);
        if (!m.hasMatch()) continue;
        QString name = m.captured(1).trimmed();
        if (name.contains(QRegularExpression("Vengeance RGB|Dominator Platinum RGB|Gigabyte.*(Fusion|B660)|B660M DS3H|IT5702|Corsair.*DRAM",QRegularExpression::CaseInsensitiveOption)))
            found << name;
    }
    return found;
}

class Foco : public QWidget {
    QSettings prefs{"Focotron","Focotron"};
    QSystemTrayIcon tray;
    QMenu menu;
    QProcess rgb;
    QLabel *status, *devices;
    QPushButton *setup;
    QStringList names;
    QString pending, queued;
    QTimer timeout;
    bool scanning = false;
    QString selected() { return prefs.value("color","AB65FF").toString(); }
    void display(QString s) {
        status->setText(s);
        tray.setToolTip("Focotrón · "+s);
    }
    void showMain() { showNormal(); raise(); activateWindow(); }
    void error(QString s) {
        pending.clear();
        queued.clear();
        display(s);
        if (!isVisible()) showMain();
    }
    void run(QStringList args) {
        rgb.start("openrgb",args);
        timeout.start(45000);
    }
    void apply() {
        QStringList args;
        auto unique = names;
        unique.removeDuplicates();
        for (auto name : unique) args << "--device" << name << "--color" << pending;
        scanning = false;
        display("Aplicando color…");
        run(args);
    }
    void finished(int code, QProcess::ExitStatus exit) {
        timeout.stop();
        auto out = QString::fromUtf8(rgb.readAllStandardOutput());
        auto err = QString::fromUtf8(rgb.readAllStandardError());
        status->setToolTip((out+err).right(3000));
        if (code || exit != QProcess::NormalExit || (out+err).contains(QRegularExpression("cannot find device|invalid device|device not found|no devices found|invalid color",QRegularExpression::CaseInsensitiveOption))) {
            error("OpenRGB no completó la operación. Revisa los permisos.");
            return;
        }
        if (scanning) {
            names = targets(out);
            if (names.isEmpty()) {
                devices->setText("Sin dispositivos internos compatibles");
                error("Revisa los permisos de OpenRGB y vuelve a detectar.");
                setup->show();
                return;
            }
            QStringList counts;
            auto unique = names;
            unique.removeDuplicates();
            for (auto n : unique) counts << QString("%1 × %2").arg(names.count(n)).arg(n);
            devices->setText(counts.join("\n"));
            setup->setVisible(QDir("/dev").entryList({"i2c-*"},QDir::System).isEmpty());
            if (!pending.isEmpty()) { apply(); return; }
            display("Listo para controlar las luces");
        } else {
            bool off = pending=="000000";
            prefs.setValue("off",off);
            if (!off) prefs.setValue("color",pending);
            prefs.sync();
            display(off ? "Apagado enviado" : "Color enviado  ·  #"+pending);
            pending.clear();
        }
        if (!queued.isEmpty()) {
            auto next=queued;
            queued.clear();
            command(next);
        }
    }
public:
    void command(QString c) {
        if (c=="show") { showMain(); return; }
        if (rgb.state()!=QProcess::NotRunning) {
            queued=c;
            display("Se aplicará al terminar…");
            return;
        }
        if (QStandardPaths::findExecutable("openrgb").isEmpty()) {
            devices->setText("Falta instalar OpenRGB");
            setup->show();
            error("Abre la guía para activar el control de luces.");
            return;
        }
        if (c=="toggle") c=prefs.value("off",false).toBool()?"on":"off";
        if (c=="on") c=selected();
        if (c=="off") c="000000";
        if (c=="scan") c.clear();
        if (!c.isEmpty() && !QRegularExpression("^[0-9A-F]{6}$").match(c).hasMatch()) return;
        pending=c;
        if (names.isEmpty() || c.isEmpty()) {
            scanning=true;
            display("Buscando luces…");
            run({"--list-devices"});
        } else apply();
    }
    Foco() {
        setWindowTitle("Focotrón");
        setFixedWidth(400);
        setStyleSheet(R"(
          QWidget { background:#151522; color:#faf8ff; font: 15px sans-serif; }
          QLabel#headline { font: bold 30px sans-serif; }
          QLabel#hint { color:#bab9cf; font-size:13px; }
          QPushButton { border:1px solid #44415e; background:#2b293f; border-radius:13px; padding:12px; font-weight:bold; }
          QPushButton:hover { background:#413c62; }
          QPushButton#on {background:#c6fb75;color:#182315;}
          QPushButton#on:hover {background:#e0ffaa;}
          QMenu::item {padding:8px 16px;} QMenu::item:selected {background:#413c62;}
        )");
        auto layout=new QVBoxLayout(this);
        layout->setContentsMargins(24,18,24,24);
        layout->setSpacing(13);
        auto label=[&](QString text,QString id="") {
            auto l=new QLabel(text);
            l->setTextFormat(Qt::PlainText);
            l->setObjectName(id);
            l->setAlignment(Qt::AlignCenter);
            l->setWordWrap(true);
            layout->addWidget(l);
            return l;
        };
        label("")->setPixmap(windowIcon().pixmap(108,108));
        label("Focotrón","headline");
        devices=label("Iluminación de la PC","hint");
        auto row=new QHBoxLayout;
        layout->addLayout(row);
        auto button=[&](QString title,QString cmd,QBoxLayout *box) {
            auto b=new QPushButton(title);
            b->setCursor(Qt::PointingHandCursor);
            box->addWidget(b);
            connect(b,&QPushButton::clicked,this,[this,cmd]{command(cmd);});
            return b;
        };
        button("Encender","on",row)->setObjectName("on");
        button("Apagar","off",row);
        auto palette=new QHBoxLayout;
        layout->addLayout(palette);
        for (QString color : {"FF526E","FFAC52","BDFA78","42E5ED","AB65FF","FF76CC","FFFFFF"}) {
            auto swatch=button("",color,palette);
            swatch->setAccessibleName("Color #"+color);
            swatch->setToolTip("#"+color);
            swatch->setFixedSize(36,36);
            swatch->setStyleSheet("QPushButton{border-radius:18px;background:#"+color+";border:3px solid #151522;} QPushButton:hover{border:2px solid white;}");
        }
        auto options=new QHBoxLayout;
        layout->addLayout(options);
        button("Modo noche","240903",options)->setToolTip("Ámbar tenue");
        button("Detectar","scan",options);
        status=label("","hint");
        setup=new QPushButton("Cómo activar las luces");
        layout->addWidget(setup);
        setup->hide();
        connect(setup,&QPushButton::clicked,this,[this]{
            QMessageBox msg(this);
            msg.setWindowTitle("Activar en Arch Linux");
            msg.setText("Ejecuta en tu terminal y luego pulsa Detectar. Si la placa no aparece, cierra sesión y vuelve a entrar.");
            msg.setInformativeText("sudo pacman -S --needed openrgb && sudo modprobe i2c-dev && sudo udevadm trigger --subsystem-match=hidraw && sudo udevadm trigger --subsystem-match=i2c-dev");
            msg.setTextInteractionFlags(Qt::TextSelectableByMouse);
            msg.exec();
        });
        tray.setIcon(windowIcon());
        menu.addAction("Abrir Focotrón",this,[this]{showMain();});
        menu.addSeparator();
        menu.addAction("Encender",this,[this]{command("on");});
        menu.addAction("Apagar",this,[this]{command("off");});
        menu.addAction("Modo noche",this,[this]{command("240903");});
        menu.addSeparator();
        menu.addAction("Salir",qApp,&QApplication::quit);
        tray.setContextMenu(&menu);
        connect(&tray,&QSystemTrayIcon::activated,this,[this](auto reason){if(reason==QSystemTrayIcon::Trigger) showMain();});
        tray.show();
        qApp->setQuitOnLastWindowClosed(!QSystemTrayIcon::isSystemTrayAvailable());
        timeout.setSingleShot(true);
        connect(&timeout,&QTimer::timeout,&rgb,&QProcess::kill);
        connect(&rgb,&QProcess::finished,this,&Foco::finished);
        connect(&rgb,&QProcess::errorOccurred,this,[this](auto e){
            if(e==QProcess::FailedToStart) {timeout.stop();error("No se pudo abrir OpenRGB.");}
        });
    }
};

int main(int argc,char **argv) {
    QApplication app(argc,argv);
    app.setDesktopFileName("focotron");
    app.setWindowIcon(QIcon(app.applicationDirPath()+"/focotron.png"));
    QString cmd=app.arguments().value(1,"show");
    auto path=QStandardPaths::writableLocation(QStandardPaths::RuntimeLocation)+"/focotron.sock";
    QLockFile lock(path+".lock");
    if(!lock.tryLock()) {
        QLocalSocket client;
        client.connectToServer(path);
        if(!client.waitForConnected(1500)) return 1;
        client.write(cmd.toUtf8()+"\n");
        client.flush();
        client.waitForDisconnected(1500);
        return 0;
    }
    QLocalServer server;
    QLocalServer::removeServer(path);
    if(!server.listen(path)) return 1;
    Foco window;
    QObject::connect(&server,&QLocalServer::newConnection,&window,[&]{
        auto s=server.nextPendingConnection();
        QObject::connect(s,&QLocalSocket::readyRead,s,[s,&window]{
            if(s->canReadLine()) {window.command(QString::fromUtf8(s->readLine()).trimmed());s->disconnectFromServer();}
        });
        QObject::connect(s,&QLocalSocket::disconnected,s,&QObject::deleteLater);
    });
    if(cmd=="show") {window.show();cmd="scan";}
    window.command(cmd);
    return app.exec();
}
