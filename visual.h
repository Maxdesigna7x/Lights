#pragma once
#include <QtWidgets>

inline QPixmap bulb(int h) {
    QPixmap pix(h*2,h*2);
    pix.setDevicePixelRatio(2);
    pix.fill(Qt::transparent);
    QPainter p(&pix);
    p.setRenderHint(QPainter::Antialiasing);
    p.scale(h/174.,h/174.);
    p.translate(87,4);
    QLinearGradient ink(0,0,0,165);
    ink.setColorAt(0,QColor("#d8d1c6"));
    ink.setColorAt(1,QColor("#8c8479"));
    p.setPen(QPen(ink,h<32?7:4.8,Qt::SolidLine,Qt::RoundCap,Qt::RoundJoin));
    QPainterPath b;
    b.moveTo(-23,128);
    b.cubicTo(-34,122,-18,115,-43,85);
    b.cubicTo(-70,52,-46,0,0,0);
    b.cubicTo(46,0,70,52,43,85);
    b.cubicTo(18,115,34,122,23,128);
    b.closeSubpath();
    b.moveTo(-23,128); b.lineTo(-23,147);
    b.quadTo(-23,153,-17,153); b.lineTo(17,153);
    b.quadTo(23,153,23,147); b.lineTo(23,128);
    b.moveTo(-22,140); b.lineTo(22,140);
    b.moveTo(-14,153); b.cubicTo(-10,169,10,169,14,153);
    b.moveTo(-39,53); b.quadTo(-36,16,0,14);
    b.moveTo(-7,128); b.cubicTo(-9,80,-10,56,-20,59);
    b.cubicTo(-40,79,40,79,20,59);
    b.cubicTo(10,56,9,80,7,128);
    p.drawPath(b);
    return pix;
}

class Swatch : public QPushButton {
public:
    QColor color;
    Swatch(QColor c):color(c) {setFixedSize(36,36);setCheckable(true);}
    void paintEvent(QPaintEvent*) override {
        QPainter p(this);
        p.setRenderHint(QPainter::Antialiasing);
        p.setPen(Qt::NoPen);
        p.setBrush(QColor::fromRgbF(color.redF()*.72+.18,color.greenF()*.72+.16,color.blueF()*.72+.18));
        p.drawEllipse(QPointF(18,18),16.7,16.7);
        if(isChecked() || underMouse() || hasFocus()) {
            p.setBrush(Qt::NoBrush);
            p.setPen(QPen(QColor("#121317"),3));
            p.drawEllipse(QPointF(18,18),12.6,12.6);
        }
    }
};

class Frame : public QWidget {
    void paintEvent(QPaintEvent*) override {
        QPainter p(this);
        p.setRenderHint(QPainter::Antialiasing);
        QPainterPath shape;
        shape.addRoundedRect(QRectF(rect()).adjusted(.6,.6,-.6,-.6),10,10);
        p.fillPath(shape,QColor("#121317"));
        p.save();
        p.setClipPath(shape);
        p.fillRect(0,0,width(),35,QColor("#1f2022"));
        p.restore();
        p.setPen(QPen(QColor("#37383b"),1.2));
        p.drawPath(shape);
        p.drawPixmap(10,8,bulb(19));
        p.setPen(QColor("#ececef"));
        p.drawText(33,0,200,35,Qt::AlignVCenter,"Focotrón");
    }
    void mousePressEvent(QMouseEvent *e) override {
        if(e->button()==Qt::LeftButton && e->position().y()<35)
            windowHandle()->startSystemMove();
    }
    void toggleSize() { isMaximized()?showNormal():showMaximized(); }
    void mouseDoubleClickEvent(QMouseEvent *e) override {
        if(e->position().y()<35) toggleSize();
    }
public:
    Frame() {
        setWindowFlag(Qt::FramelessWindowHint);
        setAttribute(Qt::WA_TranslucentBackground);
        setWindowTitle("Focotrón");
        setStyleSheet(R"(
          QWidget {color:#e5e6ea;font:14px "Adwaita Sans";}
          QLabel#headline {font-size:34px;font-weight:700;}
          QLabel#hint {color:#9c9da5;font-size:16px;}
          QPushButton {background:#202126;border:2px solid #33353b;border-radius:9px;font-size:18px;font-weight:600;}
          QPushButton:hover, QPushButton:focus {background:#2d2f36;border-color:#575961;}
          QPushButton#on {background:#30362c;border-color:#839362;}
          QPushButton#on:hover {background:#3e4836;border-color:#a6bb7c;}
          QPushButton:pressed {background:#16171a;}
          QPushButton#chrome {background:transparent;border:0;font-size:17px;border-radius:5px;}
          QPushButton#chrome:hover {background:#393a3d;}
          QMessageBox {background:#202126;}
          QMessageBox QPushButton {padding:6px 14px;}
        )");
        auto outer=new QVBoxLayout(this);
        outer->setContentsMargins(2,1,2,0);
        outer->setSpacing(0);
        auto bar=new QHBoxLayout;
        bar->setSpacing(0);
        bar->addStretch();
        outer->addLayout(bar);
        auto control=[&](QString glyph,QString title,auto action) {
            auto b=new QPushButton(glyph);
            b->setObjectName("chrome");
            b->setAccessibleName(title);
            b->setToolTip(title);
            b->setFocusPolicy(Qt::NoFocus);
            b->setFixedSize(51,34);
            bar->addWidget(b);
            connect(b,&QPushButton::clicked,this,action);
        };
        control("−","Minimizar",[this]{showMinimized();});
        control("□","Maximizar o restaurar",[this]{toggleSize();});
        control("×","Cerrar",[this]{close();});
        auto body=new QWidget;
        body->setFixedWidth(396);
        outer->addWidget(body,1,Qt::AlignCenter);
        content=new QVBoxLayout(body);
        content->setContentsMargins(25,35,25,28);
        content->setSpacing(0);
    }
    QVBoxLayout *content;
};
