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

#include "visual.h"

class Foco : public Frame {
    QList<Swatch*> colors;
    void markColor() {
        for(auto b:colors)
            b->setChecked(b->color==QColor("#"+selected()));
    }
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
            markColor();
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
        auto layout=content;
        auto label=[&](QString text,QString id="") {
            auto l=new QLabel(text);
            l->setTextFormat(Qt::PlainText);
            l->setObjectName(id);
            l->setAlignment(Qt::AlignCenter);
            l->setWordWrap(true);
            layout->addWidget(l);
            return l;
        };
        label("")->setPixmap(bulb(108));
        layout->addSpacing(17);
        label("Focotrón","headline");
        layout->addSpacing(8);
        devices=label("Iluminación de la PC","hint");
        devices->setMinimumHeight(46);
        layout->addSpacing(35);
        auto row=new QHBoxLayout;
        layout->addLayout(row);
        auto button=[&](QString title,QString cmd,QBoxLayout *box) {
            auto b=new QPushButton(title);
            b->setCursor(Qt::PointingHandCursor);
            box->setSpacing(13);
            b->setFixedHeight(46);
            box->addWidget(b,1);
            connect(b,&QPushButton::clicked,this,[this,cmd]{command(cmd);});
            return b;
        };
        auto on=button("Encender","on",row);
        on->setObjectName("on");
        auto glow=new QGraphicsDropShadowEffect(on);
        glow->setColor(QColor(165,196,90,78));
        glow->setBlurRadius(17);
        glow->setOffset(0,0);
        on->setGraphicsEffect(glow);
        button("Apagar","off",row);
        layout->addSpacing(25);
        auto palette=new QHBoxLayout;
        layout->addLayout(palette);
        palette->setContentsMargins(2,0,2,0);
        for (QString color : {"FF526E","FFAC52","BDFA78","42E5ED","AB65FF","FF76CC","FFFFFF"}) {
            if(!colors.isEmpty()) palette->addStretch();
            auto swatch=new Swatch(QColor("#"+color));
            colors.append(swatch);
            palette->addWidget(swatch);
            swatch->setAccessibleName("Color #"+color);
            swatch->setToolTip("#"+color);
            swatch->setCursor(Qt::PointingHandCursor);
            connect(swatch,&QPushButton::clicked,this,[this,color]{
                markColor();
                command(color);
            });
        }
        markColor();
        layout->addSpacing(25);
        auto options=new QHBoxLayout;
        layout->addLayout(options);
        button("Modo noche","240903",options)->setToolTip("Ámbar tenue");
        button("Detectar","scan",options);
        layout->addSpacing(25);
        status=label("","hint");
        status->setMinimumHeight(23);
        setup=new QPushButton("Cómo activar las luces");
        setup->setFixedHeight(46);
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
        menu.setStyleSheet("QMenu{background:#202126;color:#eee;} QMenu::item{padding:7px 14px;} QMenu::item:selected{background:#414349;}");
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
    app.setWindowIcon(QIcon(app.applicationDirPath()+"/focotron-draw.png"));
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
